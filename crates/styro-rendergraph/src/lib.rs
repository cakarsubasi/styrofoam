//! styrofoam rendergraph
use ahash::AHashMap;
use bytemuck::NoUninit;
use raw_window_handle::{RawDisplayHandle, RawWindowHandle};
use std::{marker::PhantomData, range::Range};
use styro_rhi::{
    self as rhi, SwapchainDeviceRHI, SwapchainRHI, ash::vk::ClearValue, traits::*,
    window::SwapchainCommandRHI,
};

use crate::{
    Load::Inherit,
    caches::{Caches, ImageResource, PhysicalResource},
    resource::{
        BufferHandle, ImageDesc, ImageHandle, LogicalResource, LogicalResourceDescriptor,
        Persistent, Res, ResourceKind, ResourceUsage, Sampler,
    },
    schedule::{Access, BarrierInfo, PassOrder, schedule},
    shader::{Shader, ShaderSource},
};

mod caches;

pub mod free_list;
pub mod gpu_bump;
pub mod pass;
pub mod resource;
mod schedule;
mod shader;

pub struct RenderGraph {
    device: rhi::Device,
    graphics_queue: rhi::Queue,
    swapchain: rhi::Swapchain,
    caches: Caches,
    frame_index: u64,
    semaphore: rhi::Semaphore,
}

type AccessSpan = Range<usize>;

type LogicalId = usize;
type PhysicalId = usize;
type PersistentId = usize;
type PassId = usize;

struct ResourceNode {
    kind: ResourceKind,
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
    _label: Option<String>,
    // actual pass to be recorded
    pass: Box<dyn FnOnce(PassContext<'graph, '_>) + 'frame>,
    // every resource access for this pass
    accesses: AccessSpan, // <Access> frame->accesses
    sort_key: Option<PassOrder>,
    barrier: Option<BarrierInfo>,
}

impl<'graph, 'frame> Pass<'graph, 'frame> {
    fn new(
        _label: Option<String>,
        pass: impl FnOnce(PassContext<'graph, '_>) + 'frame,
        accesses: AccessSpan,
    ) -> Self {
        Self {
            _label,
            pass: Box::new(pass),
            accesses,
            sort_key: None,
            barrier: None,
        }
    }
}

/// A frame in the rendergraph
///
/// - Use [new_pass](Self::new_pass) to start a new pass.
/// - Use [run](Self::run) to execute recorded passes.
///
/// Passes are scheduled based on resource dependencies based on the
/// following principles.
/// - A pass that produces a resource that another pass consumes will
///   be scheduled earlier than that pass.
/// - If two passes write to the same resource are scheduled relative
///   to their recording order.
/// - If two passes read from the same resource, they are not sequenced
///   relative to each other except when required by a different resource.
pub struct Frame<'graph, 'frame> {
    graph: &'graph mut RenderGraph,
    passes: Vec<Pass<'graph, 'frame>>,
    accesses: Vec<Access>,
    resources: Vec<ResourceNode>, // Res(id) -> ResourceNode
    persistent: AHashMap<PersistentId, LogicalId>,
}

/// Builder for a single pass
pub struct PassBuilder<'graph, 'frame, 'pass> {
    label: Option<&'pass str>,
    frame: &'pass mut Frame<'graph, 'frame>,
    accesses: AccessSpan, // <Access> frame->accesses,
}

pub struct PassContext<'graph, 'pass> {
    /// The command buffer belonging to this pass
    ///
    /// Probably should not be used directly externally, unless you
    /// want to cause a lot of carnage. But provided just in case.
    pub command_buffer: &'pass mut rhi::CommandBuffer,
    frame_in_flight_index: usize,
    graph: &'pass mut RenderGraph,
    resources: &'pass Vec<ResourceNode>,
    _pass: PhantomData<&'graph ()>,
}

impl<'graph, 'frame, 'pass> PassBuilder<'graph, 'frame, 'pass> {
    /// Declare a dependency
    pub fn input_ref<T: LogicalResource>(&mut self, id: Res<T>, usage: impl ResourceUsage) {
        self.frame.accesses.push(Access {
            resource: id.id,
            access: usage.access_type(),
            stage: usage.stage(),
        });
        self.accesses.end += 1;
    }

    /// Emit a resource
    pub fn output_ref<D: LogicalResourceDescriptor>(
        &mut self,
        desc: D,
        usage: impl ResourceUsage,
    ) -> Res<D::Resource> {
        let resource_id = self.frame.resources.len();
        let persistent_id = usage.persist_id();
        self.frame.resources.push(ResourceNode {
            kind: desc.into_kind(),
            physical: None,
            persist: persistent_id,
        });
        if let Some(persistent_id) = persistent_id {
            self.frame.persistent.insert(persistent_id, resource_id);
        }
        self.frame.accesses.push(Access {
            resource: resource_id,
            access: usage.access_type(),
            stage: usage.stage(),
        });
        self.accesses.end += 1;
        unsafe { Res::from_idx(resource_id) }
    }

    /// Provide the pass
    pub fn build(self, callback: impl FnOnce(PassContext<'graph, '_>) + 'frame) {
        let pass = Box::new(callback);
        self.frame.passes.push(Pass::new(
            self.label.map(|str| String::from(str)),
            pass,
            self.accesses,
        ));
    }
}

impl<'graph, 'frame> Frame<'graph, 'frame> {
    pub fn new_pass<'pass>(
        &'pass mut self,
        _name: &'pass str,
    ) -> PassBuilder<'graph, 'frame, 'pass> {
        let span_start = self.accesses.len();
        PassBuilder {
            label: Some(_name),
            frame: self,
            accesses: AccessSpan {
                start: span_start,
                end: span_start,
            },
        }
    }

    pub fn shader<S: ShaderSource, P>(
        &mut self,
        _source: S,
        _raster: rhi::RasterInfo,
        _blend: Option<rhi::BlendInfo>,
    ) -> Shader<'frame, P> {
        todo!()
    }

    pub fn sampler(&mut self, info: &rhi::SamplerInfo) -> Sampler {
        let device = self.graph.device_mut();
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
        // created this frame, or already imported into it
        if let Some(logical_id) = self.persistent.get(&(persistent.id.get() as usize)) {
            return unsafe { Res::from_idx(*logical_id) };
        }
        // created in an earlier frame
        if let Some(physical_id) = self
            .graph
            .caches
            .persistent_mapping
            .get(&(persistent.id.get() as usize))
        {
            let resource_id = self.resources.len();
            self.resources.push(ResourceNode {
                kind: ResourceKind::External,
                physical: Some(*physical_id),
                persist: Some(persistent.id.get() as usize),
            });
            // Every use must share one logical id, or dependencies between uses are lost
            self.persistent
                .insert(persistent.id.get() as usize, resource_id);
            unsafe { Res::from_idx(resource_id) }
        } else {
            unreachable!()
        }
    }

    pub fn swapchain_image(&self) -> Res<ImageHandle> {
        // Safety: we insert the swapchain image to the first slot
        unsafe { Res::from_idx(0) }
    }

    pub fn delete<T: LogicalResource>(&mut self, _res: Persistent<T>) {
        // Do nothing for now
        //todo!()
    }

    fn get_swapchain_image_physical_resource(&self) -> rhi::GpuImage {
        let frame_idx = self.graph.frame_index;
        let frame_in_flight_idx = (frame_idx % FRAMES_IN_FLIGHT as u64) as usize;
        let swapchain_image = self.swapchain_image();
        let swapchain_image = self.graph.caches.transient_caches[frame_in_flight_idx]
            .get_resource::<ImageHandle>(swapchain_image.id);
        swapchain_image.unwrap().owner
    }

    pub fn run(mut self) {
        let frame_idx = self.graph.frame_index;
        let frame_in_flight_idx = (frame_idx % FRAMES_IN_FLIGHT as u64) as usize;

        let swapchain_image = self.get_swapchain_image_physical_resource();
        schedule(&mut self.passes, &self.accesses);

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
        // Persistent resources may still be in use by earlier frames
        command_buffer.barrier(
            rhi::Stage::ALL_COMMANDS,
            rhi::Stage::ALL_COMMANDS,
            rhi::Hazard::None,
        );
        for pass in self.passes {
            if let Some(barrier) = pass.barrier {
                command_buffer.barrier(barrier.before, barrier.after, rhi::Hazard::None);
            }
            (pass.pass)(PassContext {
                frame_in_flight_index: frame_in_flight_idx,
                command_buffer: &mut command_buffer,
                graph: self.graph,
                resources: &self.resources,
                _pass: PhantomData,
            });
        }
        command_buffer.signal_after(rhi::Stage::ALL_COMMANDS, &self.graph.semaphore, frame_idx);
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

    pub fn get_desc<T: LogicalResource>(&self, render_target: Res<T>) -> T::Descriptor {
        // TODO: less hacky approach to handling swapchain bs
        if render_target.id == 0 {
            <T as LogicalResource>::Descriptor::from_kind(ResourceKind::Image(ImageDesc {
                desc: *self.get_swapchain_image_physical_resource().info(),
            }))
        } else {
            LogicalResourceDescriptor::from_kind(self.resources[render_target.id].kind)
        }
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
                        surface_format: rhi::SurfaceFormat {
                            format,
                            color_space: rhi::ColorSpace::SrgbNonlinear,
                        },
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
            persist: None,
            physical: None,
        };
        let swapchain_physical = PhysicalResource::Image(ImageResource {
            owner: swapchain_image,
            heap_idx: 0,
        });
        let _physical = transient_cache.insert_external(&mut swapchain_node, swapchain_physical);

        Frame {
            graph: self,
            passes: vec![],
            accesses: vec![],
            resources: vec![swapchain_node],
            persistent: AHashMap::new(),
        }
    }

    pub fn device_mut(&mut self) -> &mut rhi::Device {
        &mut self.device
    }
}

pub struct ImageRegion {
    pub offset: [u32; 3],
    pub extent: [u32; 3],
}

impl<'graph, 'pass> PassContext<'graph, 'pass> {
    fn get_backing<T: LogicalResource>(&self, resource: Res<T>) -> &T::PhysicalResource {
        let caches = &self.graph.caches;
        let node = &self.resources[resource.id];
        let cache = if node.persist.is_some() {
            &caches.persistent_cache
        } else {
            &caches.transient_caches[self.frame_in_flight_index]
        };
        let res = cache.get_resource::<T>(node.physical.unwrap()).unwrap();
        res
    }

    pub fn get<T: LogicalResource>(&self, res: Res<T>) -> T {
        LogicalResource::from_physical(self.get_backing(res))
    }

    pub fn copy_to_buffer<T: NoUninit>(&mut self, buffer: Res<BufferHandle>, data: &[T]) {
        let physical = self.get_backing(buffer);
        let buffer: *mut u8 = self.graph.device.buffer_host_addr(physical.owner);
        let data_bytes: &[u8] = bytemuck::cast_slice(data);
        unsafe {
            buffer.copy_from_nonoverlapping(data_bytes.as_ptr(), data_bytes.len());
        }
    }

    pub fn copy_to_image<T: NoUninit>(
        &mut self,
        image: Res<ImageHandle>,
        data: &[T], /* something goes here */
        region: Option<ImageRegion>,
    ) {
        let physical = self.get_backing(image);
        let dst_image = physical.owner;

        let data_bytes: &[u8] = bytemuck::cast_slice(data);
        let staging = self.graph.caches.bump[self.frame_in_flight_index].bump(data_bytes);

        let region = if let Some(region) = region {
            dst_image.crop(region.offset, region.extent)
        } else {
            dst_image.full_region()
        };
        self.command_buffer.copy_to_image(staging, region);
    }

    pub fn blit_image(&mut self, src_image: Res<ImageHandle>, dst_image: Res<ImageHandle>) {
        let physical = self.get_backing(src_image);
        let src_image = physical.owner;
        let physical = self.get_backing(dst_image);
        let dst_image = physical.owner;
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

    pub fn render_pass2(&mut self) -> RenderPass<'graph, '_, 'pass> {
        todo!()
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
    Inherit(ClearValue),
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
        let image = image.owner;
        let load_op = match self.load {
            Load::Load => rhi::LoadOp::Load,
            Load::Clear(_, _, _, _) => rhi::LoadOp::Clear,
            Inherit(_) => todo!(),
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
