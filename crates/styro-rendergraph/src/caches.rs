use ahash::AHashMap;

use styro_rhi as rhi;
use styro_rhi::traits::*;

use crate::{
    PersistentId, PhysicalId, ResourceNode,
    free_list::FreeList,
    gpu_bump::GpuBump,
    resource::{LogicalResource, ResourceKind},
};

pub struct Caches {
    pub transient_caches: Vec<GraphResources>,
    pub persistent_cache: GraphResources,
    pub persistent_mapping: AHashMap<PersistentId, PhysicalId>,
    pub bump: Vec<GpuBump>,
}

impl Caches {
    pub fn new(device: &mut rhi::Device, frames_in_flight: u32) -> Self {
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

pub struct BufferResource {
    pub owner: rhi::GpuPtr,
    pub bda: u64,
}

pub struct ImageResource {
    pub owner: rhi::GpuImage,
    pub heap_idx: u32,
}

pub enum PhysicalResource {
    Buffer(BufferResource),
    Image(ImageResource),
}

pub struct GraphResources {
    mapping: AHashMap<ResourceKind, Vec<ObjRef>>,
    resources: FreeList<PhysicalResource>, // ResourceNode.physical_id -> PhysicalResource
    heap_assignment: FreeList<()>,
    image_heap_offset: u32,
    generation: usize,
}

struct ObjRef {
    idx: usize,
    generation: usize,
}

impl GraphResources {
    pub fn new(image_heap_offset: u32) -> Self {
        Self {
            mapping: AHashMap::new(),
            resources: FreeList::new(),
            heap_assignment: FreeList::new(),
            image_heap_offset,
            generation: 0,
        }
    }

    pub fn insert_external(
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
    pub fn remove_external(&mut self, kind: ResourceKind, physical_id: usize) {
        self.resources.remove(physical_id);
        self.mapping.get_mut(&kind).map(|v| {
            v.iter()
                .position(|obj| obj.idx == physical_id)
                .map(|pos| v.swap_remove(pos));
        });
    }

    pub fn get_or_create(
        &mut self,
        device: &mut rhi::Device,
        node: &mut ResourceNode,
    ) -> PhysicalId {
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
                PhysicalResource::Buffer(BufferResource { owner: buffer, bda })
            }
            ResourceKind::Image(image_desc) => {
                let image = device.create_image(&image_desc.desc);
                let heap_idx = self.heap_assignment.insert(()) as u32;
                let heap_idx = self.image_heap_offset + heap_idx;
                device.write_sampled_image_descriptor(heap_idx, image);
                device.write_storage_image_descriptor(heap_idx, image);
                PhysicalResource::Image(ImageResource {
                    owner: image,
                    heap_idx,
                })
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

    pub fn get_resource<T>(&self, id: PhysicalId) -> Option<&T::PhysicalResource>
    where
        T: LogicalResource,
    {
        self.resources.get(id).and_then(T::unwrap_physical)
    }

    pub fn increment_generation(&mut self) {
        self.generation += 1;
    }

    pub fn garbage_collect(&mut self, device: &mut rhi::Device, generation_diff: usize) {
        let should_collect_resource =
            |info: &&ObjRef| info.generation + generation_diff <= self.generation;
        for resource in self
            .mapping
            .values()
            .flatten()
            .filter(should_collect_resource)
            .map(|info| self.resources.remove(info.idx))
        {
            match resource {
                PhysicalResource::Buffer(BufferResource { owner, bda: _ }) => unsafe {
                    device.destroy_buffer(owner);
                },
                // TODO: free heap_idx as well
                PhysicalResource::Image(ImageResource { owner, heap_idx }) => unsafe {
                    device.destroy_image(owner);
                    self.heap_assignment
                        .remove((heap_idx - self.image_heap_offset) as usize);
                },
            }
        }
        for resource in self.mapping.values_mut() {
            resource.retain(|x| !should_collect_resource(&x));
        }
    }
}
