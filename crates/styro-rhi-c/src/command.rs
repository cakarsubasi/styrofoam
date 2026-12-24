use std::ffi::{c_char, c_void};

use styro_rhi::{
    BlendInfo, CommandRHI as _, DepthStencilInfo, GpuImage, GpuPtr, Hazard, ImageCopyRegion,
    RenderingInfo, Stage, SwapchainCommandRHI as _, debug::DebugCommandRHI as _,
};

use crate::util::{cstr, destroy_box, slice};
use crate::*;

/// [CommandBuffer](styro_rhi::CommandBuffer)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styDestroyCommandBuffer(command_buffer: *mut StyCommandBuffer) {
    unsafe { destroy_box(command_buffer) }
}

/// [CommandRHI::copy_buffer](styro_rhi::CommandRHI::copy_buffer)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styCmdCopyBuffer(
    command_buffer: *mut StyCommandBuffer,
    src_buffer: GpuPtr,
    dst_buffer: GpuPtr,
) {
    unsafe { (*command_buffer).0.copy_buffer(src_buffer, dst_buffer) }
}

/// [CommandRHI::copy_to_image](styro_rhi::CommandRHI::copy_to_image)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styCmdCopyBufferToImage(
    command_buffer: *mut StyCommandBuffer,
    src_buffer: GpuPtr,
    p_dst_image: *const ImageCopyRegion,
) {
    unsafe { (*command_buffer).0.copy_to_image(src_buffer, *p_dst_image) }
}

/// [CommandRHI::copy_from_image](styro_rhi::CommandRHI::copy_from_image)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styCmdCopyImageToBuffer(
    command_buffer: *mut StyCommandBuffer,
    p_src_image: *const ImageCopyRegion,
    dst_buffer: GpuPtr,
) {
    unsafe {
        (*command_buffer)
            .0
            .copy_from_image(*p_src_image, dst_buffer)
    }
}

/// [CommandRHI::copy_image](styro_rhi::CommandRHI::copy_image)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styCmdCopyImage(
    command_buffer: *mut StyCommandBuffer,
    p_src_image: *const ImageCopyRegion,
    p_dst_image: *const ImageCopyRegion,
) {
    unsafe { (*command_buffer).0.copy_image(*p_src_image, *p_dst_image) }
}

/// [CommandRHI::bind_descriptor_heap](styro_rhi::CommandRHI::bind_descriptor_heap)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styCmdBindDescriptorHeap(
    command_buffer: *mut StyCommandBuffer,
    resource_heap: GpuPtr,
    sampler_heap: GpuPtr,
) {
    unsafe {
        (*command_buffer)
            .0
            .bind_descriptor_heap(resource_heap, sampler_heap)
    }
}

/// [CommandRHI::barrier](styro_rhi::CommandRHI::barrier)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styCmdPipelineBarrier(
    command_buffer: *mut StyCommandBuffer,
    before: Stage,
    after: Stage,
    hazards: Hazard,
) {
    unsafe { (*command_buffer).0.barrier(before, after, hazards) }
}

/// [CommandRHI::signal_after](styro_rhi::CommandRHI::signal_after)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styCmdSignalAfter(
    command_buffer: *mut StyCommandBuffer,
    stage: Stage,
    semaphore: StySemaphore,
    value: u64,
) {
    unsafe {
        semaphore.with_command_buffer(&mut (*command_buffer).0, |cb, s| {
            cb.signal_after(stage, s, value)
        });
    }
}

/// [CommandRHI::wait_before](styro_rhi::CommandRHI::wait_before)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styCmdWaitBefore(
    command_buffer: *mut StyCommandBuffer,
    stage: Stage,
    semaphore: StySemaphore,
    value: u64,
) {
    unsafe {
        semaphore.with_command_buffer(&mut (*command_buffer).0, |cb, s| {
            cb.wait_before(stage, s, value)
        });
    }
}

/// [CommandRHI::set_pipeline](styro_rhi::CommandRHI::set_pipeline)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styCmdSetPipeline(
    command_buffer: *mut StyCommandBuffer,
    bind_point: StyPipelineBindPoint,
    pipeline: StyPipeline,
) {
    unsafe {
        pipeline.with_command_buffer(&mut (*command_buffer).0, bind_point, |cb, p| {
            cb.set_pipeline(p)
        });
    }
}

/// [CommandRHI::set_depth_stencil_state](styro_rhi::CommandRHI::set_depth_stencil_state)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styCmdSetDepthStencilState(
    command_buffer: *mut StyCommandBuffer,
    p_state: *const DepthStencilInfo,
) {
    unsafe {
        (*command_buffer)
            .0
            .set_depth_stencil_state(p_state.as_ref())
    }
}

/// [CommandRHI::set_blend_state](styro_rhi::CommandRHI::set_blend_state)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styCmdSetBlendState(
    command_buffer: *mut StyCommandBuffer,
    p_state: *const BlendInfo,
) {
    unsafe { (*command_buffer).0.set_blend_state(p_state.as_ref()) }
}

/// [CommandRHI::set_scissor](styro_rhi::CommandRHI::set_scissor)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styCmdSetScissor(
    command_buffer: *mut StyCommandBuffer,
    offset_x: u32,
    offset_y: u32,
    extent_x: u32,
    extent_y: u32,
) {
    unsafe {
        (*command_buffer)
            .0
            .set_scissor([offset_x, offset_y], [extent_x, extent_y]);
    }
}

/// [CommandRHI::dispatch](styro_rhi::CommandRHI::dispatch)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styCmdDispatch(
    command_buffer: *mut StyCommandBuffer,
    data_size: u32,
    p_data: *const c_void,
    group_count_x: u32,
    group_count_y: u32,
    group_count_z: u32,
) {
    unsafe {
        (*command_buffer).0.dispatch(
            slice(p_data.cast(), data_size),
            [group_count_x, group_count_y, group_count_z],
        )
    }
}

/// [CommandRHI::dispatch_indirect](styro_rhi::CommandRHI::dispatch_indirect)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styCmdDispatchIndirect(
    command_buffer: *mut StyCommandBuffer,
    data_size: u32,
    p_data: *const c_void,
    indirect_buffer: GpuPtr,
) {
    unsafe {
        (*command_buffer)
            .0
            .dispatch_indirect(slice(p_data.cast(), data_size), indirect_buffer)
    }
}

/// [CommandRHI::begin_rendering](styro_rhi::CommandRHI::begin_rendering)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styCmdBeginRendering(
    command_buffer: *mut StyCommandBuffer,
    p_rendering_info: *const StyRenderingInfo,
) {
    unsafe {
        let info = &*p_rendering_info;
        let color_attachments: Vec<_> =
            slice(info.p_color_attachments, info.color_attachment_count)
                .iter()
                .map(|attachment| attachment.to_color())
                .collect();
        let depth_attachment = info.p_depth_attachment.as_ref();
        let stencil_attachment = info.p_stencil_attachment.as_ref();
        (*command_buffer).0.begin_rendering(&RenderingInfo {
            color_attachments: &color_attachments,
            depth_attachment: depth_attachment.map(|a| a.to_depth_stencil()),
            stencil_attachment: stencil_attachment.map(|a| a.to_depth_stencil()),
        });
    }
}

/// [CommandRHI::end_rendering](styro_rhi::CommandRHI::end_rendering)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styCmdEndRendering(command_buffer: *mut StyCommandBuffer) {
    unsafe { (*command_buffer).0.end_rendering() }
}

/// [CommandRHI::draw](styro_rhi::CommandRHI::draw)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styCmdDraw(
    command_buffer: *mut StyCommandBuffer,
    data_size: u32,
    p_data: *const c_void,
    vertex_count: u32,
    instance_count: u32,
) {
    unsafe {
        (*command_buffer).0.draw(
            slice(p_data.cast(), data_size),
            vertex_count,
            instance_count,
        )
    }
}

/// [CommandRHI::draw_indexed](styro_rhi::CommandRHI::draw_indexed)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styCmdDrawIndexed(
    command_buffer: *mut StyCommandBuffer,
    data_size: u32,
    p_data: *const c_void,
    index_buffer: GpuPtr,
    instance_count: u32,
) {
    unsafe {
        (*command_buffer).0.draw_indexed(
            slice(p_data.cast(), data_size),
            index_buffer,
            instance_count,
        )
    }
}

/// [CommandRHI::draw_indexed_indirect](styro_rhi::CommandRHI::draw_indexed_indirect)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styCmdDrawIndexedIndirect(
    command_buffer: *mut StyCommandBuffer,
    data_size: u32,
    p_data: *const c_void,
    index_buffer: GpuPtr,
    indirect_buffer: GpuPtr,
) {
    unsafe {
        (*command_buffer).0.draw_indexed_indirect(
            slice(p_data.cast(), data_size),
            index_buffer,
            indirect_buffer,
        )
    }
}

/// [CommandRHI::draw_meshlets](styro_rhi::CommandRHI::draw_meshlets)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styCmdDrawMeshTasks(
    command_buffer: *mut StyCommandBuffer,
    data_size: u32,
    p_data: *const c_void,
    group_count_x: u32,
    group_count_y: u32,
    group_count_z: u32,
) {
    unsafe {
        (*command_buffer).0.draw_meshlets(
            slice(p_data.cast(), data_size),
            [group_count_x, group_count_y, group_count_z],
        )
    }
}

/// [CommandRHI::draw_meshlets_indirect](styro_rhi::CommandRHI::draw_meshlets_indirect)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styCmdDrawMeshTasksIndirect(
    command_buffer: *mut StyCommandBuffer,
    data_size: u32,
    p_data: *const c_void,
    indirect_buffer: GpuPtr,
) {
    unsafe {
        (*command_buffer)
            .0
            .draw_meshlets_indirect(slice(p_data.cast(), data_size), indirect_buffer)
    }
}

/// [SwapchainCommandRHI::begin_presenting](styro_rhi::SwapchainCommandRHI::begin_presenting)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styCmdBeginPresenting(
    command_buffer: *mut StyCommandBuffer,
    swapchain_image: GpuImage,
) {
    unsafe { (*command_buffer).0.begin_presenting(swapchain_image) }
}

/// [debug::DebugCommandRHI::debug_label](styro_rhi::debug::DebugCommandRHI::debug_label)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styCmdInsertDebugLabel(
    command_buffer: *const StyCommandBuffer,
    p_label: *const c_char,
    p_color: *const f32,
) {
    unsafe {
        let color = p_color.cast::<[f32; 4]>().read();
        (*command_buffer).0.debug_label(cstr(p_label), color);
    }
}

/// [debug::DebugCommandRHI::debug_begin_region](styro_rhi::debug::DebugCommandRHI::debug_begin_region)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styCmdBeginDebugLabel(
    command_buffer: *const StyCommandBuffer,
    p_label: *const c_char,
    p_color: *const f32,
) {
    unsafe {
        let color = p_color.cast::<[f32; 4]>().read();
        (*command_buffer).0.debug_begin_region(cstr(p_label), color);
    }
}

/// [debug::DebugCommandRHI::debug_end_region](styro_rhi::debug::DebugCommandRHI::debug_end_region)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styCmdEndDebugLabel(command_buffer: *const StyCommandBuffer) {
    unsafe { (*command_buffer).0.debug_end_region() }
}
