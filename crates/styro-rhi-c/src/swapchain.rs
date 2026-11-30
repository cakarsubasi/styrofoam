use styro_rhi::{
    GpuImage, SurfaceFormat, SwapchainDeviceRHI as _, SwapchainInfo, SwapchainRHI as _,
};

use crate::util::{destroy_box, enumerate};
use crate::*;

/// [SwapchainDeviceRHI::enumerate_surface_formats](styro_rhi::SwapchainDeviceRHI::enumerate_surface_formats)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styEnumerateSurfaceFormats(
    device: *const StyDevice,
    p_window_system_data: *const StyWindowSystemData,
    p_surface_format_count: *mut u32,
    p_surface_formats: *mut SurfaceFormat,
) -> StyResult {
    unsafe {
        let window = (*p_window_system_data).to_rhi();
        let formats = (*device).0.enumerate_surface_formats(&window);
        enumerate(
            formats.into_iter(),
            p_surface_format_count,
            p_surface_formats,
        )
    }
}

/// [SwapchainDeviceRHI::create_swapchain](styro_rhi::SwapchainDeviceRHI::create_swapchain)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styCreateSwapchain(
    device: *const StyDevice,
    queue: *const StyQueue,
    p_window_system_data: *const StyWindowSystemData,
    p_create_info: *const SwapchainInfo,
    p_swapchain: *mut *mut StySwapchain,
) -> StyResult {
    unsafe {
        let window = (*p_window_system_data).to_rhi();
        let result = (*device)
            .0
            .create_swapchain(&(*queue).0, &window, &*p_create_info);
        result
            .map(|swapchain| {
                p_swapchain.write(Box::into_raw(Box::new(StySwapchain(swapchain))));
            })
            .into()
    }
}

/// [Swapchain](styro_rhi::Swapchain)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styDestroySwapchain(swapchain: *mut StySwapchain) {
    unsafe { destroy_box(swapchain) }
}

/// [SwapchainRHI::recreate_swapchain](styro_rhi::SwapchainRHI::recreate_swapchain)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styRecreateSwapchain(
    swapchain: *mut StySwapchain,
    p_create_info: *const SwapchainInfo,
) -> StyResult {
    unsafe { (*swapchain).0.recreate_swapchain(&*p_create_info).into() }
}

/// [SwapchainRHI::acquire_next_image](styro_rhi::SwapchainRHI::acquire_next_image)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styAcquireNextImage(
    swapchain: *mut StySwapchain,
    p_image: *mut GpuImage,
) -> StyResult {
    unsafe {
        let result = (*swapchain).0.acquire_next_image();
        result.map(|image| p_image.write(image)).into()
    }
}

/// [SwapchainRHI::present](styro_rhi::SwapchainRHI::present)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styPresentSwapchain(
    swapchain: *mut StySwapchain,
    swapchain_image: GpuImage,
) -> StyResult {
    unsafe { (*swapchain).0.present(swapchain_image).into() }
}
