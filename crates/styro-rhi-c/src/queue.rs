use std::ffi::c_char;
use std::mem::ManuallyDrop;
use std::ptr;

use styro_rhi::{CommandBuffer, QueueRHI as _, debug::DebugQueueRHI as _};

use crate::util::{cstr, destroy_box, slice};
use crate::*;

/// [Queue](styro_rhi::Queue)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styDestroyQueue(queue: *mut StyQueue) {
    unsafe { destroy_box(queue) }
}

/// [QueueRHI::begin_recording](styro_rhi::QueueRHI::begin_recording)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styQueueBeginRecording(
    queue: *mut StyQueue,
    command_pool: u32,
    p_command_buffer: *mut *mut StyCommandBuffer,
) {
    unsafe {
        let command_buffer = (*queue).0.begin_recording(command_pool);
        p_command_buffer.write(Box::into_raw(Box::new(StyCommandBuffer(command_buffer))));
    }
}

/// [QueueRHI::submit](styro_rhi::QueueRHI::submit)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styQueueSubmit(
    queue: *mut StyQueue,
    command_buffer_count: u32,
    pp_command_buffers: *const *mut StyCommandBuffer,
) -> StyResult {
    unsafe {
        // `submit` takes the command buffers by value in a contiguous slice. These are bitwise copies
        // which are never dropped, so ownership stays with the boxes held by the caller.
        let copies: Vec<ManuallyDrop<CommandBuffer>> =
            slice(pp_command_buffers, command_buffer_count)
                .iter()
                .map(|&command_buffer| ManuallyDrop::new(ptr::read(&(*command_buffer).0)))
                .collect();
        // `ManuallyDrop<T>` has the same layout as `T`
        let command_buffers =
            std::slice::from_raw_parts(copies.as_ptr().cast::<CommandBuffer>(), copies.len());
        (*queue).0.submit(command_buffers).into()
    }
}

/// [debug::DebugQueueRHI::debug_label](styro_rhi::debug::DebugQueueRHI::debug_label)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styQueueInsertDebugLabel(
    queue: *const StyQueue,
    p_label: *const c_char,
    p_color: *const f32,
) {
    unsafe {
        let color = p_color.cast::<[f32; 4]>().read();
        (*queue).0.debug_label(cstr(p_label), color);
    }
}

/// [debug::DebugQueueRHI::debug_begin_region](styro_rhi::debug::DebugQueueRHI::debug_begin_region)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styQueueBeginDebugLabel(
    queue: *const StyQueue,
    p_label: *const c_char,
    p_color: *const f32,
) {
    unsafe {
        let color = p_color.cast::<[f32; 4]>().read();
        (*queue).0.debug_begin_region(cstr(p_label), color);
    }
}

/// [debug::DebugQueueRHI::debug_end_region](styro_rhi::debug::DebugQueueRHI::debug_end_region)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styQueueEndDebugLabel(queue: *const StyQueue) {
    unsafe { (*queue).0.debug_end_region() }
}
