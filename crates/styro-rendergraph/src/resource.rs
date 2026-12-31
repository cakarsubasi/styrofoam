use std::{
    marker::PhantomData,
    num::{NonZero, NonZeroU64},
    sync::atomic::AtomicU64,
};

use styro_rhi as rhi;

use crate::{
    PersistentId,
    caches::{BufferResource, ImageResource, PhysicalResource},
};

pub struct Persistent<T> {
    pub(crate) id: NonZero<u64>,
    _marker: PhantomData<fn() -> T>,
}

static PERSISTENT_COUNTER: AtomicU64 = AtomicU64::new(1);

impl<T: LogicalResource> Persistent<T> {
    pub fn new() -> Self {
        let id =
            NonZero::new(PERSISTENT_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
                .unwrap();
        Self {
            id,
            _marker: PhantomData,
        }
    }
}

pub trait LogicalResource {
    type Descriptor: LogicalResourceDescriptor;

    type PhysicalResource;

    fn from_physical(physical: &Self::PhysicalResource) -> Self;

    fn unwrap_physical(physical: &PhysicalResource) -> Option<&Self::PhysicalResource>;
}

/// Description of a logical resource, as recorded in the graph before any physical allocation
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum ResourceKind {
    Buffer(BufferDesc),
    Image(ImageDesc),
    SwapchainImage,
    // TODO: clearly this is not a good solution
    // for the indexing issue
    External,
}

pub trait LogicalResourceDescriptor {
    type Resource: LogicalResource;

    /// Convert this description into the type-erased form stored in the graph
    fn into_kind(self) -> ResourceKind;

    fn from_kind(kind: ResourceKind) -> Self;
}

#[repr(transparent)]
#[derive(bytemuck::NoUninit, Clone, Copy)]
pub struct GpuPtr<T: bytemuck::NoUninit> {
    addr: u64,
    _marker: PhantomData<fn() -> T>,
}

#[repr(C)]
#[derive(bytemuck::NoUninit, Clone, Copy)]
pub struct Sampler {
    id: u32,
}

impl Sampler {
    pub(crate) unsafe fn from_idx(id: u32) -> Self {
        Self { id }
    }
}

#[repr(C)]
#[derive(bytemuck::NoUninit, Clone, Copy)]
pub struct CombinedImageSampler {
    image: u32,
    sampler: u32,
}

impl CombinedImageSampler {
    pub fn new(image: ImageHandle, sampler: Sampler) -> Self {
        Self {
            image: image.heap_idx as u32,
            sampler: sampler.id,
        }
    }
}

pub struct BufferHandle {
    pub(crate) addr: u64,
}

impl BufferHandle {
    pub fn new(addr: u64) -> Self {
        Self { addr }
    }

    pub fn ptr<T: bytemuck::NoUninit>(&self) -> GpuPtr<T> {
        GpuPtr {
            addr: self.addr,
            _marker: PhantomData,
        }
    }
}

impl LogicalResource for BufferHandle {
    type Descriptor = BufferDesc;

    type PhysicalResource = BufferResource;

    fn from_physical(physical: &Self::PhysicalResource) -> Self {
        Self { addr: physical.bda }
    }

    fn unwrap_physical(physical: &PhysicalResource) -> Option<&Self::PhysicalResource> {
        if let PhysicalResource::Buffer(buffer_resource) = physical {
            Some(buffer_resource)
        } else {
            None
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BufferDesc {
    pub size: u32,
    pub location: rhi::Memory,
}

impl BufferDesc {
    pub fn upload(size: usize) -> Self {
        Self {
            size: size as u32,
            location: rhi::Memory::Upload,
        }
    }

    pub fn gpu(size: usize) -> Self {
        Self {
            size: size as u32,
            location: rhi::Memory::GpuOnly,
        }
    }

    pub fn readback(size: usize) -> Self {
        Self {
            size: size as u32,
            location: rhi::Memory::Cached,
        }
    }
}

impl LogicalResourceDescriptor for BufferDesc {
    type Resource = BufferHandle;

    fn into_kind(self) -> ResourceKind {
        ResourceKind::Buffer(self)
    }

    fn from_kind(kind: ResourceKind) -> Self {
        if let ResourceKind::Buffer(desc) = kind {
            desc
        } else {
            panic!()
        }
    }
}

pub struct Res<T> {
    pub(crate) id: usize,
    _marker: PhantomData<T>,
}
impl<T> PartialEq for Res<T> {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl<T> Copy for Res<T> {}
impl<T> Clone for Res<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Res<T> {
    pub(crate) unsafe fn from_idx(id: usize) -> Self {
        Self {
            id,
            _marker: PhantomData,
        }
    }
}

#[derive(Clone, Copy)]
pub enum AccessType {
    Read,
    Write,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Host,
    Transfer,
    Shader,
    VertexInput,
    ColorAttachment,
}

pub trait ResourceUsage {
    fn persist_id(&self) -> Option<PersistentId>;

    fn access_type(&self) -> AccessType;

    fn stage(&self) -> Stage;
}

pub enum BufferUsageType {
    HostWrite,
    TransferRead,
    TransferWrite,
    ShaderRead,
    ShaderWrite,
    IndexRead,
}

pub struct BufferUsage {
    usage: BufferUsageType,
    persist: Option<NonZeroU64>,
}

impl BufferUsage {
    pub fn host_write() -> Self {
        Self {
            usage: BufferUsageType::HostWrite,
            persist: None,
        }
    }

    pub fn transfer_read() -> Self {
        Self {
            usage: BufferUsageType::TransferRead,
            persist: None,
        }
    }

    pub fn transfer_write() -> Self {
        Self {
            usage: BufferUsageType::TransferWrite,
            persist: None,
        }
    }

    pub fn shader_read() -> Self {
        Self {
            usage: BufferUsageType::ShaderRead,
            persist: None,
        }
    }

    pub fn shader_write() -> Self {
        Self {
            usage: BufferUsageType::ShaderWrite,
            persist: None,
        }
    }

    pub fn index_read() -> Self {
        Self {
            usage: BufferUsageType::IndexRead,
            persist: None,
        }
    }
}

impl ResourceUsage for BufferUsage {
    fn persist_id(&self) -> Option<PersistentId> {
        self.persist.map(|id| id.get() as usize)
    }

    fn access_type(&self) -> AccessType {
        match self.usage {
            BufferUsageType::HostWrite => AccessType::Write,
            BufferUsageType::ShaderRead => AccessType::Read,
            BufferUsageType::ShaderWrite => AccessType::Write,
            BufferUsageType::IndexRead => AccessType::Read,
            BufferUsageType::TransferRead => AccessType::Read,
            BufferUsageType::TransferWrite => AccessType::Write,
        }
    }

    fn stage(&self) -> Stage {
        match self.usage {
            BufferUsageType::HostWrite => Stage::Host,
            BufferUsageType::TransferRead => Stage::Transfer,
            BufferUsageType::TransferWrite => Stage::Transfer,
            BufferUsageType::ShaderRead => Stage::Shader,
            BufferUsageType::ShaderWrite => Stage::Shader,
            BufferUsageType::IndexRead => Stage::VertexInput,
        }
    }
}

pub struct ImageHandle {
    /// Descriptor heap index
    heap_idx: u32,
}

impl LogicalResource for ImageHandle {
    type Descriptor = ImageDesc;

    type PhysicalResource = ImageResource;

    fn from_physical(physical: &Self::PhysicalResource) -> Self {
        Self {
            heap_idx: physical.heap_idx,
        }
    }

    fn unwrap_physical(physical: &PhysicalResource) -> Option<&Self::PhysicalResource> {
        if let PhysicalResource::Image(image_resource) = physical {
            Some(image_resource)
        } else {
            None
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct ImageDesc {
    pub(crate) desc: rhi::ImageInfo,
}

impl LogicalResourceDescriptor for ImageDesc {
    type Resource = ImageHandle;

    fn into_kind(self) -> ResourceKind {
        ResourceKind::Image(self)
    }

    fn from_kind(kind: ResourceKind) -> Self {
        if let ResourceKind::Image(desc) = kind {
            desc
        } else {
            panic!()
        }
    }
}

impl ImageDesc {
    pub fn color_attachment(
        width: u32,
        height: u32,
        samples: rhi::SampleCount,
        format: rhi::Format,
    ) -> Self {
        Self {
            desc: rhi::ImageInfo {
                ty: rhi::ImageType::Type2D,
                dimensions: [width, height, 1],
                sample_count: samples,
                format,
                ..Default::default()
            },
        }
    }

    pub fn sampled_2d(width: u32, height: u32, format: rhi::Format) -> Self {
        Self {
            desc: rhi::ImageInfo {
                ty: rhi::ImageType::Type2D,
                dimensions: [width, height, 1],
                format,
                ..Default::default()
            },
        }
    }
}

pub enum ImageUsageType {
    TransferRead,
    TransferWrite,
    ColorAttachmentWrite,
    DepthAttachmentWrite,
    ShaderRead,
    ShaderWrite,
}

pub struct ImageUsage {
    usage: ImageUsageType,
    persist: Option<NonZero<u64>>,
}

impl ResourceUsage for ImageUsage {
    fn persist_id(&self) -> Option<PersistentId> {
        self.persist.map(|id| id.get() as usize)
    }

    fn access_type(&self) -> AccessType {
        match self.usage {
            ImageUsageType::TransferRead => AccessType::Read,
            ImageUsageType::TransferWrite => AccessType::Write,
            ImageUsageType::ColorAttachmentWrite => AccessType::Write,
            ImageUsageType::DepthAttachmentWrite => AccessType::Write,
            ImageUsageType::ShaderRead => AccessType::Read,
            ImageUsageType::ShaderWrite => AccessType::Write,
        }
    }

    fn stage(&self) -> Stage {
        match self.usage {
            ImageUsageType::TransferRead => Stage::Transfer,
            ImageUsageType::TransferWrite => Stage::Transfer,
            ImageUsageType::ColorAttachmentWrite => Stage::ColorAttachment,
            ImageUsageType::DepthAttachmentWrite => Stage::ColorAttachment, // hmmm...
            ImageUsageType::ShaderRead => Stage::Shader,
            ImageUsageType::ShaderWrite => Stage::Shader,
        }
    }
}

impl ImageUsage {
    pub fn transfer_read() -> Self {
        Self {
            usage: ImageUsageType::TransferRead,
            persist: None,
        }
    }

    pub fn transfer_write() -> Self {
        Self {
            usage: ImageUsageType::TransferWrite,
            persist: None,
        }
    }

    pub fn color_write() -> Self {
        Self {
            usage: ImageUsageType::ColorAttachmentWrite,
            persist: None,
        }
    }

    pub fn depth_write() -> Self {
        Self {
            usage: ImageUsageType::DepthAttachmentWrite,
            persist: None,
        }
    }

    pub fn sampled() -> Self {
        Self {
            usage: ImageUsageType::ShaderRead,
            persist: None,
        }
    }

    pub fn storage() -> Self {
        Self {
            usage: ImageUsageType::ShaderWrite,
            persist: None,
        }
    }

    pub fn persist(self, handle: &Persistent<ImageHandle>) -> Self {
        Self {
            persist: Some(handle.id),
            ..self
        }
    }
}
