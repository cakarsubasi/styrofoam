use std::ffi::c_char;

use styro_rhi as rhi;

use crate::util::{destroy_box, enumerate};
use crate::*;

fn device_name(name: &str) -> [c_char; STY_MAX_DEVICE_NAME_SIZE] {
    let mut out = [0; STY_MAX_DEVICE_NAME_SIZE];
    // The last element is left as the null terminator
    for (dst, src) in out[..STY_MAX_DEVICE_NAME_SIZE - 1]
        .iter_mut()
        .zip(name.bytes())
    {
        *dst = src as c_char;
    }
    out
}

/// [enumerate_physical_devices](styro_rhi::enumerate_physical_devices)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styEnumeratePhysicalDevices(
    p_physical_device_count: *mut u32,
    p_physical_devices: *mut StyPhysicalDeviceInfo,
) -> StyResult {
    let devices = rhi::enumerate_physical_devices()
        .into_iter()
        .map(|info| StyPhysicalDeviceInfo {
            device_index: info.device_idx as u32,
            device_name: device_name(&info.device_name),
            device_features: info.device_features,
        });
    unsafe { enumerate(devices, p_physical_device_count, p_physical_devices) }
}

/// [create_device](styro_rhi::create_device)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styCreateDevice(
    p_create_info: *const StyDeviceCreateInfo,
    p_device: *mut *mut StyDevice,
) {
    unsafe {
        let info = &*p_create_info;
        let device = rhi::create_device(&rhi::DeviceCreateInfo {
            device_idx: info.device_index as usize,
            device_features: info.device_features,
            presentation: Some(info.window_system),
        });
        p_device.write(Box::into_raw(Box::new(StyDevice(device))));
    }
}

/// [Device](styro_rhi::Device)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styDestroyDevice(device: *mut StyDevice) {
    unsafe { destroy_box(device) }
}
