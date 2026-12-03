use std::ffi::{c_char, c_void};

use styro_rhi::{self as rhi, ash::vk, ash::vk::Handle as _};

use crate::util::slice;

pub const STY_ALL_MIPS: u32 = 4294967295;
pub const STY_ALL_LAYERS: u32 = 4294967295;
pub const STY_DESCRIPTOR_STRIDE: u32 = 32;
pub const STY_MAX_DEVICE_NAME_SIZE: usize = 256;

const _: () = assert!(STY_ALL_MIPS == rhi::ALL_MIPS);
const _: () = assert!(STY_ALL_LAYERS == rhi::ALL_LAYERS);
const _: () = assert!(STY_DESCRIPTOR_STRIDE as usize == rhi::util::DESCRIPTOR_STRIDE);

pub struct StyDevice(pub(crate) rhi::Device);
pub struct StyQueue(pub(crate) rhi::Queue);
pub struct StySwapchain(pub(crate) rhi::Swapchain);
pub struct StyCommandBuffer(pub(crate) rhi::CommandBuffer);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StySemaphore {
    pub(crate) handle: u64,
}

impl StySemaphore {
    pub(crate) fn new(semaphore: rhi::Semaphore) -> Self {
        Self {
            handle: semaphore.into_inner().as_raw(),
        }
    }

    pub(crate) unsafe fn into_rhi(self, device: &rhi::Device) -> rhi::Semaphore {
        let inner = vk::Semaphore::from_raw(self.handle);
        unsafe { rhi::Semaphore::from_raw_parts(device, inner) }
    }

    // Call `f` with a temporary [rhi::Semaphore] without destroying the underlying object
    pub(crate) unsafe fn with<R>(
        self,
        device: &rhi::Device,
        f: impl FnOnce(&rhi::Semaphore) -> R,
    ) -> R {
        let semaphore = unsafe { self.into_rhi(device) };
        let result = f(&semaphore);
        let _ = semaphore.into_inner();
        result
    }

    // Like `with`, but takes the device from the command buffer
    pub(crate) unsafe fn with_command_buffer(
        self,
        command_buffer: &mut rhi::CommandBuffer,
        f: impl FnOnce(&mut rhi::CommandBuffer, &rhi::Semaphore),
    ) {
        let inner = vk::Semaphore::from_raw(self.handle);
        let semaphore = unsafe { command_buffer.semaphore_from_raw_parts(inner) };
        f(command_buffer, &semaphore);
        let _ = semaphore.into_inner();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StyPipeline {
    pub(crate) handle: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub enum StyPipelineBindPoint {
    Graphics = 0,
    Compute = 1,
}

impl From<StyPipelineBindPoint> for vk::PipelineBindPoint {
    fn from(value: StyPipelineBindPoint) -> Self {
        match value {
            StyPipelineBindPoint::Graphics => vk::PipelineBindPoint::GRAPHICS,
            StyPipelineBindPoint::Compute => vk::PipelineBindPoint::COMPUTE,
        }
    }
}

impl StyPipeline {
    pub(crate) fn new(pipeline: rhi::Pipeline) -> Self {
        unsafe {
            Self {
                handle: pipeline.into_inner().as_raw(),
            }
        }
    }

    pub(crate) unsafe fn into_rhi(
        self,
        device: &rhi::Device,
        bind_point: StyPipelineBindPoint,
    ) -> rhi::Pipeline {
        let inner = vk::Pipeline::from_raw(self.handle);
        unsafe { rhi::Pipeline::from_raw_parts(device, inner, bind_point.into()) }
    }

    // Call `f` with a temporary [rhi::Pipeline] without destroying the underlying object
    pub(crate) unsafe fn with<R>(
        self,
        device: &rhi::Device,
        bind_point: StyPipelineBindPoint,
        f: impl FnOnce(&rhi::Pipeline) -> R,
    ) -> R {
        let pipeline = unsafe { self.into_rhi(device, bind_point) };
        let result = f(&pipeline);
        unsafe {
            let _ = pipeline.into_inner();
        }
        result
    }

    // Like `with`, but takes the device from the command buffer
    pub(crate) unsafe fn with_command_buffer(
        self,
        command_buffer: &mut rhi::CommandBuffer,
        bind_point: StyPipelineBindPoint,
        f: impl FnOnce(&mut rhi::CommandBuffer, &rhi::Pipeline),
    ) {
        let inner = vk::Pipeline::from_raw(self.handle);
        let pipeline = unsafe { command_buffer.pipeline_from_raw_parts(inner, bind_point.into()) };
        f(command_buffer, &pipeline);
        unsafe {
            let _ = pipeline.into_inner();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub enum StyResult {
    Success = 0,
    Incomplete = 1,
    ErrorDeviceLost = -1,
    ErrorSurfaceLost = -2,
    ErrorSwapchainOutOfDate = -3,
    ErrorOther = -4,
}

impl From<Result<(), rhi::Error>> for StyResult {
    fn from(value: Result<(), rhi::Error>) -> Self {
        match value {
            Ok(()) => StyResult::Success,
            Err(rhi::Error::DeviceLost) => StyResult::ErrorDeviceLost,
            Err(rhi::Error::SurfaceLost) => StyResult::ErrorSurfaceLost,
            Err(rhi::Error::SwapchainOutOfDate) => StyResult::ErrorSwapchainOutOfDate,
            Err(_) => StyResult::ErrorOther,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StyPhysicalDeviceInfo {
    pub device_index: u32,
    pub device_name: [c_char; STY_MAX_DEVICE_NAME_SIZE],
    pub device_features: rhi::DeviceFeatures,
}

#[repr(C)]
pub struct StyDeviceCreateInfo {
    pub device_index: u32,
    pub device_features: rhi::DeviceFeatures,
    pub window_system: rhi::WindowSystem,
}

#[repr(C)]
pub struct StyShaderIR {
    pub code_size: usize,
    pub p_code: *const u32,
    pub p_entry_point: *const c_char,
}

impl StyShaderIR {
    pub(crate) unsafe fn to_rhi(&self) -> rhi::ShaderIR<'_> {
        let words = (self.code_size / size_of::<u32>()) as u32;
        unsafe {
            rhi::ShaderIR {
                bytes: slice(self.p_code, words),
                entry: crate::util::cstr(self.p_entry_point),
            }
        }
    }
}

#[repr(C)]
pub struct StyRasterInfo {
    pub topology: rhi::Topology,
    pub cull: rhi::Cull,
    pub samples: rhi::SampleCount,
    pub alpha_to_coverage: bool,
    pub color_format_count: u32,
    pub p_color_formats: *const rhi::Format,
    pub depth_format: rhi::Format,
    pub stencil_format: rhi::Format,
    pub p_blend_state: *const rhi::BlendInfo,
}

impl StyRasterInfo {
    pub(crate) unsafe fn to_rhi(&self) -> rhi::RasterInfo<'_> {
        unsafe {
            rhi::RasterInfo {
                topology: self.topology,
                cull: self.cull,
                samples: self.samples,
                alpha_to_coverage: self.alpha_to_coverage,
                color_formats: slice(self.p_color_formats, self.color_format_count),
                depth_format: self.depth_format,
                stencil_format: self.stencil_format,
                blend_state: self.p_blend_state.as_ref().copied(),
            }
        }
    }
}

#[repr(C)]
pub struct StySamplerInfo {
    pub mag_filter: rhi::Filter,
    pub min_filter: rhi::Filter,
    pub mipmap_mode: rhi::MipmapMode,
    pub address_mode_u: rhi::SamplerAddressMode,
    pub address_mode_v: rhi::SamplerAddressMode,
    pub address_mode_w: rhi::SamplerAddressMode,
    pub anisotropy: f32,
    pub lod_bias: f32,
    pub min_lod: f32,
    pub max_lod: f32,
    pub compare_enable: bool,
    pub compare_op: rhi::CompareOp,
}

impl StySamplerInfo {
    pub(crate) fn to_rhi(&self) -> rhi::SamplerInfo {
        rhi::SamplerInfo {
            mag_filter: self.mag_filter,
            min_filter: self.min_filter,
            mipmap_mode: self.mipmap_mode,
            address_mode: [
                self.address_mode_u,
                self.address_mode_v,
                self.address_mode_w,
            ],
            anisotropy: self.anisotropy,
            lod_bias: self.lod_bias,
            lod_range: [self.min_lod, self.max_lod],
            compare_op: self.compare_enable.then_some(self.compare_op),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StyClearDepthStencilValue {
    pub depth: f32,
    pub stencil: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union StyClearValue {
    pub color: [f32; 4],
    pub depth_stencil: StyClearDepthStencilValue,
}

#[repr(C)]
pub struct StyAttachment {
    pub image: rhi::GpuImage,
    pub load_op: rhi::LoadOp,
    pub store_op: rhi::StoreOp,
    pub clear_value: StyClearValue,
    pub resolve: rhi::GpuImage,
}

impl StyAttachment {
    fn to_rhi(&self, clear_value: rhi::Clear) -> rhi::Attachment {
        rhi::Attachment {
            image: self.image,
            load_op: self.load_op,
            store_op: self.store_op,
            clear_value,
            resolve: self.resolve,
        }
    }

    pub(crate) unsafe fn to_color(&self) -> rhi::Attachment {
        let [r, g, b, a] = unsafe { self.clear_value.color };
        self.to_rhi(rhi::Clear::Color(r, g, b, a))
    }

    pub(crate) unsafe fn to_depth_stencil(&self) -> rhi::Attachment {
        let value = unsafe { self.clear_value.depth_stencil };
        self.to_rhi(rhi::Clear::DepthStencil(value.depth, value.stencil))
    }
}

#[repr(C)]
pub struct StyRenderingInfo {
    pub color_attachment_count: u32,
    pub p_color_attachments: *const StyAttachment,
    pub p_depth_attachment: *const StyAttachment,
    pub p_stencil_attachment: *const StyAttachment,
}

#[repr(C)]
pub struct StyDescriptorHeapProperties {
    pub sampler_descriptor_size: u64,
    pub image_descriptor_size: u64,
    pub buffer_descriptor_size: u64,
    pub sampler_heap_alignment: u64,
    pub resource_heap_alignment: u64,
    pub min_sampler_heap_reserved_range: u64,
    pub min_resource_heap_reserved_range: u64,
    pub max_resource_heap_size: u64,
    pub max_sampler_heap_size: u64,
    pub max_push_data_size: u64,
}

#[repr(C)]
pub struct StyResourceHeapPtr {
    pub p_host_address: *mut rhi::ImageDescriptor,
    pub descriptor_count: usize,
    pub device_address: u64,
}

#[repr(C)]
pub struct StySamplerHeapPtr {
    pub p_host_address: *mut rhi::SamplerDescriptor,
    pub descriptor_count: usize,
    pub device_address: u64,
}

#[repr(C)]
pub struct StyWindowSystemData {
    pub window_system: rhi::WindowSystem,
    pub p_display: *mut c_void,
    pub screen: i32,
    pub window: u64,
    pub instance: u64,
}
