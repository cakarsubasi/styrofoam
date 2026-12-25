use ahash::AHashMap;
use bytemuck::NoUninit;
use raw_window_handle::{RawDisplayHandle, RawWindowHandle};
use std::{marker::PhantomData, range::Range};
use styro_rhi::{
    self as rhi, SwapchainDeviceRHI, SwapchainRHI, traits::*, window::SwapchainCommandRHI,
};

use crate::{
    free_list::FreeList,
    gpu_bump::GpuBump,
    resource::{
        BufferHandle, ImageHandle, LogicalResource, LogicalResourceDescriptor, Persistent, Res,
        ResourceKind, ResourceUsage, Sampler,
    },
};

//mod caches;
mod free_list;
mod gpu_bump;
pub mod pass;
pub mod resource;

struct Caches {
    transient_caches: Vec<GraphResources>,
    persistent_cache: GraphResources,
    persistent_mapping: AHashMap<PersistentId, PhysicalId>,
    bump: Vec<GpuBump>,
}

impl Caches {
    fn new(device: &mut rhi::Device, frames_in_flight: u32) -> Self {
        Self {
            transient_caches: (0..frames_in_flight)
                .into_iter()
                .map(|frame| GraphResources::new((frame + 1) * 400))
                .collect(),
            persistent_cache: GraphResources::new(0),
            persistent_mapping: AHashMap::new(),
            bump: (0..frames_in_flight)
                .into_iter()
                .map(|_| GpuBump::new(device, 64 * 1024 * 1024))
                .collect(), // 64 megs ought to be plenty
        }
    }
}

pub struct RenderGraph {
    device: rhi::Device,
    graphics_queue: rhi::Queue,
    swapchain: rhi::Swapchain,
    caches: Caches,
    frame_index: u64,
    semaphore: rhi::Semaphore,
}

type LogicalId = usize;
type PhysicalId = usize;
type PersistentId = usize;
type PassId = usize;

enum Producer {
    // Node is produced by the current pass at `pass_index`
    Pass { pass_index: PassId },
    // Node is produced in an earlier frame or "before" the first pass
    External,
}

struct ResourceNode {
    kind: ResourceKind,
    /// Pass that produced this resource
    producer: Producer,
    /// Passes that consume this resource
    // TODO: small vec, custom allocator, or range argument
    consumers: Vec<PassId>,
    /// persistent resource id
    ///
    /// Used to persist data between frames
    persist: Option<PersistentId>,
    /// physical resource id
    ///
    /// Starts out as None and is populated during compilation
    physical: Option<PhysicalId>,
}

struct Pass<'graph, 'frame> {
    label: Option<String>,
    // actual pass to be recorded
    pass: Box<dyn FnOnce(PassContext<'graph, '_>) + 'frame>,
    // indexes into the resources vec
    outputs: Range<usize>,
    // number of non-external inputs
    input_num: usize,
    // Topological ordering in the frame
    pass_index: usize,
}

impl<'graph, 'frame> Pass<'graph, 'frame> {
    fn new(
        label: Option<String>,
        pass: impl FnOnce(PassContext<'graph, '_>) + 'frame,
        outputs: Range<usize>,
        input_num: usize,
    ) -> Self {
        Self {
            label,
            pass: Box::new(pass),
            outputs,
            input_num,
            pass_index: 0,
        }
    }
}

fn topological_sort(passes: &mut [Pass<'_, '_>], resources: &mut [ResourceNode]) -> Vec<usize> {
    // Determine passes with no or only external dependencies
    let mut input_passes = vec![];
    for (idx, pass) in passes.iter().enumerate().rev() {
        if pass.input_num == 0 {
            input_passes.push(idx);
        }
    }

    // Perform topological sort through a priority queue
    // TODO: does this ensure every node is included in the end?
    // TODO: also, passes might be included multiple times potentially
    let mut sorted = vec![];
    let mut sort_index = 0;
    let mut prio_queue = input_passes;
    while let Some(pass_id) = prio_queue.pop() {
        // We remove the node from the graph and add its ordering
        sorted.push(pass_id);
        passes[pass_id].pass_index = sort_index;
        sort_index += 1;

        // Then decrement the input dependencies of every output node
        let outputs = resources[passes[pass_id].outputs]
            .iter()
            .map(|res| res.consumers.iter())
            .flatten();
        for &pass_id in outputs {
            passes[pass_id].input_num = passes[pass_id]
                .input_num
                .checked_sub(1)
                .expect("There is a cycle in the render graph");
        }

        // The passes with 0 input dependencies become the new starting nodes
        let mut next_outputs: Vec<_> = resources[passes[pass_id].outputs]
            .iter()
            .flat_map(|res| res.consumers.iter())
            .map(|e| *e)
            .filter(|&pass_id| passes[pass_id].input_num == 0)
            .collect();
        next_outputs.sort_unstable_by(|a, b| b.cmp(a));
        next_outputs.dedup();

        prio_queue.extend(next_outputs);
    }
    // All passes must be included in our sort order and we must not repeat passes
    // TODO: add better diagnostics
    assert_eq!(sorted.len(), passes.len(), "cycle detected.");

    // Then we can use the built in stable sort to get the topological order
    passes.sort_by(|a, b| a.pass_index.cmp(&b.pass_index));
    // The sorted array now contains a mapping from the current pass indices to the original indices
    sorted
}

enum PhysicalResource {
    Buffer { owner: rhi::GpuPtr, bda: u64 },
    Image { owner: rhi::GpuImage, heap_idx: u32 },
}

struct ObjRef {
    idx: usize,
    generation: usize,
}

struct GraphResources {
    mapping: AHashMap<ResourceKind, Vec<ObjRef>>,
    resources: FreeList<PhysicalResource>, // ResourceNode.physical_id -> PhysicalResource
    heap_assignment: FreeList<()>,
    image_heap_offset: u32,
    generation: usize,
}

impl GraphResources {
    fn new(image_heap_offset: u32) -> Self {
        Self {
            mapping: AHashMap::new(),
            resources: FreeList::new(),
            heap_assignment: FreeList::new(),
            image_heap_offset,
            generation: 0,
        }
    }

    fn insert_external(
        &mut self,
        node: &mut ResourceNode,
        physical: PhysicalResource,
    ) -> PhysicalId {
        let physical_id = self.resources.insert(physical);
        node.physical = Some(physical_id);
        self.mapping.insert(
            node.kind,
            vec![ObjRef {
                idx: physical_id,
                generation: self.generation,
            }],
        );
        physical_id
    }

    // TODO: this seems to be required, but I need a less hacky
    // way of actually using it.
    fn remove_external(&mut self, kind: ResourceKind, physical_id: usize) {
        self.resources.remove(physical_id);
        self.mapping.get_mut(&kind).map(|v| {
            v.iter()
                .position(|obj| obj.idx == physical_id)
                .map(|pos| v.swap_remove(pos));
        });
    }

    fn get_or_create(&mut self, device: &mut rhi::Device, node: &mut ResourceNode) -> PhysicalId {
        if let Some(objs) = self.mapping.get_mut(&node.kind) {
            let previous_maybe = objs
                .iter_mut()
                .find(|obj| obj.generation != self.generation);

            if let Some(obj) = previous_maybe {
                obj.generation = self.generation;
                node.physical = Some(obj.idx);
                return obj.idx;
            }
        }
        // slow path
        let resource = match &node.kind {
            ResourceKind::External => {
                let physical_id = node.physical.unwrap();
                return physical_id;
            }
            ResourceKind::Buffer(buffer_desc) => {
                let buffer = device.create_buffer(&rhi::BufferInfo {
                    memory: buffer_desc.location,
                    size: buffer_desc.size as u64,
                    usage: rhi::BufferUsage::General,
                });
                let bda = device.buffer_device_addr(buffer);
                PhysicalResource::Buffer { owner: buffer, bda }
            }
            ResourceKind::Image(image_desc) => {
                let image = device.create_image(&image_desc.desc);
                let heap_idx = self.heap_assignment.insert(()) as u32;
                let heap_idx = self.image_heap_offset + heap_idx;
                device.write_sampled_image_descriptor(heap_idx, image);
                device.write_storage_image_descriptor(heap_idx, image);
                PhysicalResource::Image {
                    owner: image,
                    heap_idx,
                }
            }
            _ => unreachable!(),
        };
        let physical_id = self.resources.insert(resource);
        node.physical = Some(physical_id);
        match self.mapping.get_mut(&node.kind) {
            Some(objs) => {
                objs.push(ObjRef {
                    idx: physical_id,
                    generation: self.generation,
                });
            }
            None => {
                self.mapping.insert(
                    node.kind,
                    vec![ObjRef {
                        idx: physical_id,
                        generation: self.generation,
                    }],
                );
            }
        };
        physical_id
    }

    fn get_resource(&self, id: PhysicalId) -> Option<&PhysicalResource> {
        self.resources.get(id)
    }

    fn increment_generation(&mut self) {
        self.generation += 1;
    }

    fn garbage_collect(&mut self, device: &mut rhi::Device, generation_diff: usize) {
        for resource in self
            .mapping
            .values()
            .flatten()
            .filter(|info| info.generation + generation_diff <= self.generation)
            .map(|info| self.resources.remove(info.idx))
        {
            match resource {
                PhysicalResource::Buffer { owner, bda: _ } => unsafe {
                    device.destroy_buffer(owner);
                },
                // TODO: free heap_idx as well
                PhysicalResource::Image { owner, heap_idx } => unsafe {
                    device.destroy_image(owner);
                    self.heap_assignment
                        .remove((heap_idx - self.image_heap_offset) as usize);
                },
            }
        }
    }
}

pub struct Frame<'graph, 'frame> {
    graph: &'graph mut RenderGraph,
    passes: Vec<Pass<'graph, 'frame>>,
    resources: Vec<ResourceNode>, // Res(id) -> ResourceNode
    persistent: AHashMap<PersistentId, LogicalId>,
}

pub struct PassBuilder<'graph, 'frame, 'pass> {
    label: Option<&'pass str>,
    frame: &'pass mut Frame<'graph, 'frame>,
    input_refs: usize,
    outputs: Range<usize>,
}

pub struct PassContext<'graph, 'pass> {
    pub command_buffer: &'pass mut rhi::CommandBuffer,
    frame_in_flight_index: usize,
    graph: &'pass mut RenderGraph,
    resources: &'pass Vec<ResourceNode>,
    _pass: PhantomData<&'graph ()>,
}

impl<'graph, 'frame, 'pass> PassBuilder<'graph, 'frame, 'pass> {
    fn pass_id(&self) -> PassId {
        // This one relies on PassBuilder mutably borrowing Frame, so no new pass builders are
        // active I think
        self.frame.passes.len()
    }

    pub fn input_ref<T: LogicalResource>(&mut self, id: Res<T>, _usage: impl ResourceUsage) {
        let pass_id = self.pass_id();
        let node = &mut self.frame.resources[id.id];
        // TODO: must remove this else we don't have access to usage order of persistent resources
        if node.persist.is_none() {
            self.input_refs += 1;
            self.frame.resources[id.id].consumers.push(pass_id);
        }
    }

    pub fn output_ref<D: LogicalResourceDescriptor>(
        &mut self,
        desc: D,
        usage: impl ResourceUsage,
    ) -> Res<D::Resource> {
        let pass_id = self.pass_id();
        let resource_id = self.frame.resources.len();
        let persistent_id = usage.persist_id();
        self.frame.resources.push(ResourceNode {
            kind: desc.into_kind(),
            producer: Producer::Pass {
                pass_index: pass_id,
            },
            physical: None,
            persist: persistent_id,
            consumers: vec![],
        });
        if let Some(persistent_id) = persistent_id {
            self.frame.persistent.insert(persistent_id, resource_id);
        }
        self.outputs.end += 1;
        unsafe { Res::from_idx(resource_id) }
    }

    pub fn build(self, callback: impl FnOnce(PassContext<'graph, '_>) + 'frame) {
        let pass = Box::new(callback);
        // TODO
        self.frame.passes.push(Pass::new(
            self.label.map(|str| String::from(str)),
            pass,
            self.outputs,
            self.input_refs,
        ));
    }
}

impl<'graph, 'frame> Frame<'graph, 'frame> {
    pub fn new_pass<'pass>(
        &'pass mut self,
        _name: &'pass str,
    ) -> PassBuilder<'graph, 'frame, 'pass> {
        let outputs = Range {
            start: self.resources.len(),
            end: self.resources.len(),
        };
        PassBuilder {
            label: Some(_name),
            frame: self,
            input_refs: 0,
            outputs,
        }
    }

    pub fn sampler(&mut self, info: &rhi::SamplerInfo) -> Sampler {
        let device = &mut self.graph.device;
        device.write_sampler_descriptor(0, info);
        // TODO: get samplers done
        unsafe { Sampler::from_idx(0) }
    }

    // TODO: we need a way to map persistent ids to logical resource ids
    // (which are all technically transient ids). Presumably, these will all have
    // an "external" producer and will just be added to the list if they do not exist
    // I might also switch to a free list rather than monotonic counter for persistent
    // data.
    pub fn get(&mut self, persistent: &Persistent<ImageHandle>) -> Res<ImageHandle> {
        // hmmm...
        if let Some(logical_id) = self.persistent.get(&(persistent.id.get() as usize)) {
            return unsafe { Res::from_idx(*logical_id) };
        }
        if let Some(physical_id) = self
            .graph
            .caches
            .persistent_mapping
            .get(&(persistent.id.get() as usize))
        {
            let resource_id = self.resources.len();
            self.resources.push(ResourceNode {
                kind: ResourceKind::External,
                producer: Producer::External,
                physical: Some(*physical_id),
                persist: Some(persistent.id.get() as usize),
                consumers: vec![],
            });
            unsafe { Res::from_idx(resource_id) }
        } else {
            todo!()
        }
    }

    pub fn swapchain_image(&self) -> Res<ImageHandle> {
        // Safety: we insert the swapchain image to the first slot
        unsafe { Res::from_idx(0) }
    }

    pub fn delete<T: LogicalResource>(&mut self, _resource: Res<T>) {
        // Do nothing for now
        //todo!()
    }

    fn get_swapchain_image_physical_resource(&self) -> rhi::GpuImage {
        let frame_idx = self.graph.frame_index;
        let frame_in_flight_idx = (frame_idx % FRAMES_IN_FLIGHT as u64) as usize;
        let swapchain_image = self.swapchain_image();
        let swapchain_image = self.graph.caches.transient_caches[frame_in_flight_idx]
            .get_resource(swapchain_image.id);
        let swapchain_image =
            if let Some(PhysicalResource::Image { owner, heap_idx: _ }) = swapchain_image {
                *owner
            } else {
                unreachable!()
            };
        swapchain_image
    }

    pub fn run(mut self) {
        let frame_idx = self.graph.frame_index;
        let frame_in_flight_idx = (frame_idx % FRAMES_IN_FLIGHT as u64) as usize;

        let swapchain_image = self.get_swapchain_image_physical_resource();
        let mut passes = self.passes;
        // Compile frame
        let _ = topological_sort(&mut passes, &mut self.resources);

        // block on completion of frame (n - FRAMES_IN_FLIGHT)

        // Create or assign resources
        self.graph.caches.bump[frame_in_flight_idx].reset();
        let transient_cache = &mut self.graph.caches.transient_caches[frame_in_flight_idx];
        transient_cache.garbage_collect(&mut self.graph.device, FRAMES_IN_FLIGHT as usize + 1);
        transient_cache.increment_generation();
        for resource in self
            .resources
            .iter_mut()
            .filter(|res| res.persist.is_none())
        {
            transient_cache.get_or_create(&mut self.graph.device, resource);
        }
        let persistent_cache = &mut self.graph.caches.persistent_cache;
        persistent_cache.increment_generation();
        for resource in self
            .resources
            .iter_mut()
            .filter(|res| res.persist.is_some())
        {
            let physical_id = persistent_cache.get_or_create(&mut self.graph.device, resource);
            self.graph
                .caches
                .persistent_mapping
                .insert(resource.persist.unwrap(), physical_id);
        }

        // Perform passes
        let mut command_buffer = self
            .graph
            .graphics_queue
            .begin_recording(frame_in_flight_idx as u32);
        command_buffer.begin_presenting(swapchain_image);
        for (_idx, pass) in passes.into_iter().enumerate() {
            (pass.pass)(PassContext {
                frame_in_flight_index: frame_in_flight_idx,
                command_buffer: &mut command_buffer,
                graph: self.graph,
                resources: &self.resources,
                _pass: PhantomData,
            });
            // crude but correct after topological sort
            command_buffer.barrier(
                rhi::Stage::AllCommands,
                rhi::Stage::AllCommands,
                rhi::Hazard::None,
            );
        }
        command_buffer.signal_after(rhi::Stage::AllCommands, &self.graph.semaphore, frame_idx);
        unsafe {
            self.graph.graphics_queue.submit(&[command_buffer]).unwrap();
        }
        self.graph.swapchain.present(swapchain_image).unwrap();
        // TODO: required else we leak 1 entry per frame
        // quickly blowing up host memory usage, but this should be handled more elegantly
        let transient_cache = &mut self.graph.caches.transient_caches[frame_in_flight_idx];
        transient_cache.remove_external(
            ResourceKind::SwapchainImage,
            self.resources[0].physical.unwrap(),
        );
        self.graph.frame_index += 1;
    }
}

const FRAMES_IN_FLIGHT: u32 = 2;
impl<'graph, 'frame> RenderGraph {
    pub fn new(display_handle: RawDisplayHandle, window_handle: RawWindowHandle) -> Self {
        let window_system = rhi::window::WindowSystem::from(display_handle);
        let mut device = rhi::Device::new(&rhi::DeviceCreateInfo {
            device_idx: 0,
            // TODO: use actually available features and filter
            // sets of passes relying on specific features (particularly mesh shaders and ray tracing shaders)
            device_features: rhi::DeviceFeatures {
                descriptor_heap: false,
                dynamic_blend_state: false,
                mesh_shader: false,
                ..Default::default()
            },
            presentation: Some(window_system),
        });
        // TODO: multiple queues
        let graphics_queue = device.create_queue(rhi::QueueType::Graphics, FRAMES_IN_FLIGHT * 4, 8);
        // TODO: swapchain extents, and better format selection
        let format = if cfg!(target_os = "macos") {
            rhi::Format::B8G8R8A8_Unorm
        } else {
            rhi::Format::R8G8B8A8_Unorm
        };
        let swapchain = unsafe {
            device
                .create_swapchain(
                    &graphics_queue,
                    &rhi::WindowSystemData::from_raw_handles(display_handle, window_handle),
                    &rhi::SwapchainInfo {
                        size: FRAMES_IN_FLIGHT,
                        format,
                        color_space: rhi::ColorSpace::SrgbNonlinear,
                        preferred_extent: [0, 0],
                    },
                )
                .unwrap()
        };
        let caches = Caches::new(&mut device, FRAMES_IN_FLIGHT);
        let semaphore = device.create_semaphore(0);
        Self {
            device,
            graphics_queue,
            swapchain,
            caches,
            semaphore,
            // Semaphore starts at 0, so first frame index must be 1
            frame_index: 1,
        }
    }

    pub fn new_frame(&'graph mut self) -> Frame<'graph, 'frame> {
        // TODO: should this be here or in run/finish?
        let frame_idx = self.frame_index;
        if frame_idx > FRAMES_IN_FLIGHT as u64 {
            let to_wait = frame_idx - FRAMES_IN_FLIGHT as u64;
            self.semaphore.wait(to_wait);
        }
        let frame_in_flight_index = (self.frame_index % 2) as usize;
        let swapchain_image = self.swapchain.acquire_next_image().unwrap();
        let transient_cache = &mut self.caches.transient_caches[frame_in_flight_index];
        let mut swapchain_node = ResourceNode {
            kind: ResourceKind::SwapchainImage,
            producer: Producer::External,
            consumers: vec![],
            persist: None,
            physical: None,
        };
        let swapchain_physical = PhysicalResource::Image {
            owner: swapchain_image,
            heap_idx: 0,
        };
        let _physical = transient_cache.insert_external(&mut swapchain_node, swapchain_physical);

        Frame {
            graph: self,
            passes: vec![],
            resources: vec![swapchain_node],
            persistent: AHashMap::new(),
        }
    }

    pub fn device_mut(&mut self) -> &mut rhi::Device {
        &mut self.device
    }
}

pub trait Getter<T> {
    fn get(&self, resource: Res<T>) -> T;
}

impl Getter<BufferHandle> for PassContext<'_, '_> {
    fn get(&self, resource: Res<BufferHandle>) -> BufferHandle {
        let res = self.get_backing(resource);
        match res {
            PhysicalResource::Buffer { owner: _, bda } => BufferHandle::new(*bda),
            _ => unreachable!(),
        }
    }
}

impl Getter<ImageHandle> for PassContext<'_, '_> {
    fn get(&self, resource: Res<ImageHandle>) -> ImageHandle {
        let res = self.get_backing(resource);
        match res {
            // Safety: physical resource exists and has a descriptor
            // written to heap_idx when this call is made
            PhysicalResource::Image { owner: _, heap_idx } => unsafe {
                ImageHandle::from_idx(*heap_idx)
            },
            _ => unreachable!(),
        }
    }
}

impl<'graph, 'pass> PassContext<'graph, 'pass> {
    fn get_backing<T>(&self, resource: Res<T>) -> &PhysicalResource {
        let caches = &self.graph.caches;
        let node = &self.resources[resource.id];
        let cache = if node.persist.is_some() {
            &caches.persistent_cache
        } else {
            &caches.transient_caches[self.frame_in_flight_index]
        };
        let res = cache.get_resource(node.physical.unwrap()).unwrap();
        res
    }

    pub fn copy_to_buffer<T: NoUninit>(&mut self, buffer: Res<BufferHandle>, data: &[T]) {
        let physical = self.get_backing(buffer);
        let buffer: *mut u8 = match physical {
            PhysicalResource::Buffer { owner, bda: _ } => {
                self.graph.device.buffer_host_addr(*owner)
            }
            _ => unreachable!(),
        };
        let data_bytes: &[u8] = bytemuck::cast_slice(data);
        unsafe {
            buffer.copy_from_nonoverlapping(data_bytes.as_ptr(), data_bytes.len());
        }
    }

    pub fn copy_to_image<T: NoUninit>(
        &mut self,
        image: Res<ImageHandle>,
        data: &[T], /* something goes here */
    ) {
        let physical = self.get_backing(image);
        let dst_image = match physical {
            PhysicalResource::Image { owner, .. } => *owner,
            _ => unreachable!(),
        };
        let data_bytes: &[u8] = bytemuck::cast_slice(data);
        let staging = self.graph.caches.bump[self.frame_in_flight_index].bump(data_bytes);

        self.command_buffer
            .copy_to_image(staging, dst_image.full_region());
    }

    pub fn blit_image(&mut self, src_image: Res<ImageHandle>, dst_image: Res<ImageHandle>) {
        let physical = self.get_backing(src_image);
        let src_image = match physical {
            PhysicalResource::Image { owner, .. } => *owner,
            _ => unreachable!(),
        };
        let physical = self.get_backing(dst_image);
        let dst_image = match physical {
            PhysicalResource::Image { owner, .. } => *owner,
            _ => unreachable!(),
        };
        self.command_buffer
            .copy_image(src_image.full_region(), dst_image.full_region());
    }

    pub fn render_pass(
        &mut self,
        color_attachments: &[Attachment],
        depth_attachment: Option<&Attachment>,
        stencil_attachment: Option<&Attachment>,
    ) -> RenderPass<'graph, '_, 'pass> {
        // TODO: arena
        let color_attachments: Vec<_> = color_attachments.iter().map(|a| a.to_rhi(self)).collect();

        let rendering_info = rhi::RenderingInfo {
            color_attachments: &color_attachments,
            depth_attachment: depth_attachment.map(|a| a.to_rhi(self)),
            stencil_attachment: stencil_attachment.map(|a| a.to_rhi(self)),
        };

        self.command_buffer.begin_rendering(&rendering_info);
        RenderPass { context: self }
    }
}

pub struct RenderPass<'graph, 'frame, 'pass> {
    context: &'frame mut PassContext<'graph, 'pass>,
}

impl Drop for RenderPass<'_, '_, '_> {
    fn drop(&mut self) {
        self.context.command_buffer.end_rendering();
    }
}

impl RenderPass<'_, '_, '_> {
    pub fn scissor(&mut self, offset: [u32; 2], extent: [u32; 2]) {
        self.context.command_buffer.set_scissor(offset, extent);
    }
}

pub enum Load {
    Load,
    Clear(f32, f32, f32, f32),
    DontCare,
}

pub struct Attachment {
    pub image: Res<ImageHandle>,
    pub load: Load,
    pub store: bool,
}

impl Attachment {
    fn to_rhi(&self, pass_context: &PassContext) -> rhi::Attachment {
        let image = pass_context.get_backing(self.image);
        let image = match image {
            PhysicalResource::Image { owner, heap_idx: _ } => *owner,
            _ => unreachable!(),
        };
        let load_op = match self.load {
            Load::Load => rhi::LoadOp::Load,
            Load::Clear(_, _, _, _) => rhi::LoadOp::Clear,
            Load::DontCare => rhi::LoadOp::DontCare,
        };
        let store_op = if self.store {
            rhi::StoreOp::Store
        } else {
            rhi::StoreOp::DontCare
        };
        let clear_value = if let Load::Clear(x, y, z, w) = self.load {
            rhi::Clear::Color(x, y, z, w)
        } else {
            rhi::Clear::Color(0., 0., 0., 0.)
        };
        rhi::Attachment {
            image,
            load_op,
            store_op,
            clear_value,
            ..Default::default()
        }
    }
}
