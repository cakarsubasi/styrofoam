use std::ffi::{c_char, c_void};

use styro_rhi::{
    self as rhi, BufferInfo, DeviceRHI as _, GpuImage, GpuPtr, ImageDescriptor, ImageInfo,
    MemoryLocation, QueueType, SamplerDescriptor,
};

use crate::util::{cstr, slice};
use crate::*;

/// [DeviceRHI::create_buffer](styro_rhi::DeviceRHI::create_buffer)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styCreateBuffer(
    device: *mut StyDevice,
    p_create_info: *const BufferInfo,
    p_buffer: *mut GpuPtr,
) {
    unsafe { p_buffer.write((*device).0.create_buffer(&*p_create_info)) }
}

/// [DeviceRHI::destroy_buffer](styro_rhi::DeviceRHI::destroy_buffer)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styDestroyBuffer(device: *mut StyDevice, buffer: GpuPtr) {
    unsafe { (*device).0.destroy_buffer(buffer) }
}

/// [DeviceRHI::create_image](styro_rhi::DeviceRHI::create_image)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styCreateImage(
    device: *mut StyDevice,
    p_create_info: *const ImageInfo,
    p_image: *mut GpuImage,
) {
    unsafe { p_image.write((*device).0.create_image(&*p_create_info)) }
}

/// [DeviceRHI::destroy_image](styro_rhi::DeviceRHI::destroy_image)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styDestroyImage(device: *mut StyDevice, image: GpuImage) {
    unsafe { (*device).0.destroy_image(image) }
}

/// [DeviceRHI::buffer_host_addr](styro_rhi::DeviceRHI::buffer_host_addr)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styGetBufferHostAddress(
    device: *const StyDevice,
    buffer: GpuPtr,
) -> *mut c_void {
    unsafe { (*device).0.buffer_host_addr(buffer).cast() }
}

/// [DeviceRHI::buffer_device_addr](styro_rhi::DeviceRHI::buffer_device_addr)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styGetBufferDeviceAddress(
    device: *const StyDevice,
    buffer: GpuPtr,
) -> u64 {
    unsafe { (*device).0.buffer_device_addr(buffer) }
}

/// [DeviceRHI::invalidate_memory_region](styro_rhi::DeviceRHI::invalidate_memory_region)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styInvalidateMemoryRegion(
    device: *const StyDevice,
    buffer: GpuPtr,
    location: MemoryLocation,
) {
    unsafe { (*device).0.invalidate_memory_region(buffer, location) }
}

/// [DeviceRHI::get_image_descriptor](styro_rhi::DeviceRHI::get_image_descriptor)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styGetImageDescriptor(
    device: *const StyDevice,
    image: GpuImage,
    p_descriptor: *mut ImageDescriptor,
) {
    unsafe { p_descriptor.write((*device).0.get_image_descriptor(image)) }
}

/// [DeviceRHI::get_image_descriptor_rw](styro_rhi::DeviceRHI::get_image_descriptor_rw)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styGetImageDescriptorRW(
    device: *const StyDevice,
    image: GpuImage,
    p_descriptor: *mut ImageDescriptor,
) {
    unsafe { p_descriptor.write((*device).0.get_image_descriptor_rw(image)) }
}

/// [DeviceRHI::get_sampler_descriptor](styro_rhi::DeviceRHI::get_sampler_descriptor)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styGetSamplerDescriptor(
    device: *const StyDevice,
    p_sampler_info: *const StySamplerInfo,
    p_descriptor: *mut SamplerDescriptor,
) {
    unsafe {
        let info = (*p_sampler_info).to_rhi();
        p_descriptor.write((*device).0.get_sampler_descriptor(&info));
    }
}

/// [DeviceRHI::write_sampled_image_descriptor](styro_rhi::DeviceRHI::write_sampled_image_descriptor)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styWriteSampledImageDescriptor(
    device: *mut StyDevice,
    index: u32,
    image: GpuImage,
) {
    unsafe {
        (*device)
            .0
            .write_sampled_image_descriptor(index as usize, image)
    }
}

/// [DeviceRHI::write_storage_image_descriptor](styro_rhi::DeviceRHI::write_storage_image_descriptor)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styWriteStorageImageDescriptor(
    device: *mut StyDevice,
    index: u32,
    image: GpuImage,
) {
    unsafe {
        (*device)
            .0
            .write_storage_image_descriptor(index as usize, image)
    }
}

/// [DeviceRHI::write_sampler_descriptor](styro_rhi::DeviceRHI::write_sampler_descriptor)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styWriteSamplerDescriptor(
    device: *mut StyDevice,
    index: u32,
    p_sampler_info: *const StySamplerInfo,
) {
    unsafe {
        let info = (*p_sampler_info).to_rhi();
        (*device).0.write_sampler_descriptor(index as usize, &info);
    }
}

/// [DeviceRHI::create_queue](styro_rhi::DeviceRHI::create_queue)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styCreateQueue(
    device: *mut StyDevice,
    queue_type: QueueType,
    command_pool_count: u32,
    command_buffers_per_pool: u32,
    p_queue: *mut *mut StyQueue,
) {
    unsafe {
        let queue =
            (*device)
                .0
                .create_queue(queue_type, command_pool_count, command_buffers_per_pool);
        p_queue.write(Box::into_raw(Box::new(StyQueue(queue))));
    }
}

/// [DeviceRHI::create_semaphore](styro_rhi::DeviceRHI::create_semaphore)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styCreateSemaphore(
    device: *mut StyDevice,
    initial_value: u64,
    p_semaphore: *mut StySemaphore,
) {
    unsafe {
        let semaphore = (*device).0.create_semaphore(initial_value);
        p_semaphore.write(StySemaphore::new(semaphore));
    }
}

/// [Semaphore](styro_rhi::Semaphore)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styDestroySemaphore(device: *mut StyDevice, semaphore: StySemaphore) {
    unsafe { drop(semaphore.into_rhi(&(*device).0)) }
}

/// [Semaphore::wait](styro_rhi::Semaphore::wait)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styWaitSemaphore(
    device: *const StyDevice,
    semaphore: StySemaphore,
    value: u64,
) {
    unsafe { semaphore.with(&(*device).0, |s| s.wait(value)) }
}

/// [DeviceRHI::wait_semaphores](styro_rhi::DeviceRHI::wait_semaphores)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styWaitSemaphores(
    device: *const StyDevice,
    semaphore_count: u32,
    p_semaphores: *const StySemaphore,
    p_values: *const u64,
) {
    unsafe {
        let device = &(*device).0;
        let semaphores: Vec<_> = slice(p_semaphores, semaphore_count)
            .iter()
            .map(|semaphore| semaphore.into_rhi(device))
            .collect();
        device.wait_semaphores(&semaphores, slice(p_values, semaphore_count));
        for semaphore in semaphores {
            let _ = semaphore.into_inner();
        }
    }
}

/// [Semaphore::get_value](styro_rhi::Semaphore::get_value)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styGetSemaphoreCounterValue(
    device: *const StyDevice,
    semaphore: StySemaphore,
) -> u64 {
    unsafe { semaphore.with(&(*device).0, |s| s.get_value()) }
}

/// [DeviceRHI::create_compute_pipeline](styro_rhi::DeviceRHI::create_compute_pipeline)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styCreateComputePipeline(
    device: *mut StyDevice,
    p_compute_ir: *const StyShaderIR,
    p_pipeline: *mut StyPipeline,
) {
    unsafe {
        let compute_ir = (*p_compute_ir).to_rhi();
        let pipeline = (*device).0.create_compute_pipeline(&compute_ir);
        p_pipeline.write(StyPipeline::new(pipeline));
    }
}

/// [DeviceRHI::create_graphics_pipeline](styro_rhi::DeviceRHI::create_graphics_pipeline)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styCreateGraphicsPipeline(
    device: *mut StyDevice,
    p_vertex_ir: *const StyShaderIR,
    p_fragment_ir: *const StyShaderIR,
    p_raster_info: *const StyRasterInfo,
    p_pipeline: *mut StyPipeline,
) {
    unsafe {
        let vertex_ir = (*p_vertex_ir).to_rhi();
        let fragment_ir = (*p_fragment_ir).to_rhi();
        let raster_info = (*p_raster_info).to_rhi();
        let pipeline = (*device)
            .0
            .create_graphics_pipeline(&vertex_ir, &fragment_ir, &raster_info);
        p_pipeline.write(StyPipeline::new(pipeline));
    }
}

/// [DeviceRHI::create_meshlet_pipeline](styro_rhi::DeviceRHI::create_meshlet_pipeline)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styCreateMeshletPipeline(
    device: *mut StyDevice,
    p_task_ir: *const StyShaderIR,
    p_meshlet_ir: *const StyShaderIR,
    p_fragment_ir: *const StyShaderIR,
    p_raster_info: *const StyRasterInfo,
    p_pipeline: *mut StyPipeline,
) {
    unsafe {
        let task_ir = p_task_ir.as_ref().map(|ir| ir.to_rhi());
        let meshlet_ir = (*p_meshlet_ir).to_rhi();
        let fragment_ir = (*p_fragment_ir).to_rhi();
        let raster_info = (*p_raster_info).to_rhi();
        let pipeline = (*device).0.create_meshlet_pipeline(
            task_ir.as_ref(),
            &meshlet_ir,
            &fragment_ir,
            &raster_info,
        );
        p_pipeline.write(StyPipeline::new(pipeline));
    }
}

/// [Pipeline](styro_rhi::Pipeline)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styDestroyPipeline(device: *mut StyDevice, pipeline: StyPipeline) {
    // The bind point does not affect destruction
    let bind_point = StyPipelineBindPoint::Graphics;
    unsafe { drop(pipeline.into_rhi(&(*device).0, bind_point)) }
}

/// [Device::set_object_name](styro_rhi::Device::set_object_name)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn stySetBufferName(
    device: *const StyDevice,
    buffer: GpuPtr,
    p_name: *const c_char,
) {
    unsafe { (*device).0.set_object_name(buffer, cstr(p_name)) }
}

/// [Device::set_image_name](styro_rhi::Device::set_image_name)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn stySetImageName(
    device: *const StyDevice,
    image: GpuImage,
    p_name: *const c_char,
) {
    unsafe { (*device).0.set_image_name(image, cstr(p_name)) }
}

/// [Semaphore::set_object_name](styro_rhi::Semaphore::set_object_name)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn stySetSemaphoreName(
    device: *const StyDevice,
    semaphore: StySemaphore,
    p_name: *const c_char,
) {
    unsafe {
        let name = cstr(p_name);
        semaphore.with(&(*device).0, |s| s.set_object_name(name));
    }
}

/// [Pipeline::set_object_name](styro_rhi::Pipeline::set_object_name)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn stySetPipelineName(
    device: *const StyDevice,
    pipeline: StyPipeline,
    p_name: *const c_char,
) {
    // The bind point does not affect naming
    let bind_point = StyPipelineBindPoint::Graphics;
    unsafe {
        let name = cstr(p_name);
        pipeline.with(&(*device).0, bind_point, |p| p.set_object_name(name));
    }
}

/// [Device::get_descriptor_heap_properties](styro_rhi::Device::get_descriptor_heap_properties)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styGetDescriptorHeapProperties(
    device: *const StyDevice,
    p_properties: *mut StyDescriptorHeapProperties,
) {
    unsafe {
        let properties = (*device).0.get_descriptor_heap_properties();
        p_properties.write(StyDescriptorHeapProperties {
            sampler_descriptor_size: properties.sampler_descriptor_size,
            image_descriptor_size: properties.image_descriptor_size,
            buffer_descriptor_size: properties.buffer_descriptor_size,
            sampler_heap_alignment: properties.sampler_heap_alignment,
            resource_heap_alignment: properties.resource_heap_alignment,
            min_sampler_heap_reserved_range: properties.min_sampler_heap_reserved_range,
            min_resource_heap_reserved_range: properties.min_resource_heap_reserved_range,
            max_resource_heap_size: properties.max_resource_heap_size,
            max_sampler_heap_size: properties.max_sampler_heap_size,
            max_push_data_size: properties.max_push_data_size,
        });
    }
}

/// [util::align_resource_heap](styro_rhi::util::align_resource_heap)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styAlignResourceHeap(
    device: *const StyDevice,
    p_heap: *mut GpuPtr,
    p_heap_ptr: *mut StyResourceHeapPtr,
) {
    unsafe {
        let heap = rhi::util::align_resource_heap(&(*device).0, &mut *p_heap);
        p_heap_ptr.write(StyResourceHeapPtr {
            p_host_address: heap.host_address(),
            descriptor_count: heap.len(),
            device_address: heap.device_address(),
        });
    }
}

/// [util::align_sampler_heap](styro_rhi::util::align_sampler_heap)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styAlignSamplerHeap(
    device: *const StyDevice,
    p_heap: *mut GpuPtr,
    p_heap_ptr: *mut StySamplerHeapPtr,
) {
    unsafe {
        let heap = rhi::util::align_sampler_heap(&(*device).0, &mut *p_heap);
        p_heap_ptr.write(StySamplerHeapPtr {
            p_host_address: heap.host_address(),
            descriptor_count: heap.len(),
            device_address: heap.device_address(),
        });
    }
}
