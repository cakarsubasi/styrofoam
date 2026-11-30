use std::ffi::{c_ulong, c_void};
use std::num::NonZero;
use std::ptr::{self, NonNull};

use styro_rhi::{WindowSystem, WindowSystemData};

use crate::*;

impl StyWindowSystemData {
    pub(crate) unsafe fn to_rhi(&self) -> WindowSystemData {
        let pointer = |p: *mut c_void| NonNull::new(p).expect("Window system handle is null");
        let window = || pointer(self.window as *mut c_void);
        unsafe {
            match self.window_system {
                WindowSystem::AppKit => WindowSystemData::from_app_kit(window()),
                WindowSystem::UiKit => WindowSystemData::from_ui_kit(window()),
                WindowSystem::Windows => WindowSystemData::from_win32(
                    NonZero::new(self.window as isize).expect("HWND is null"),
                    NonZero::new(self.instance as isize).expect("HINSTANCE is null"),
                ),
                WindowSystem::Wayland => {
                    WindowSystemData::from_wayland(pointer(self.p_display), window())
                }
                WindowSystem::Xlib => {
                    WindowSystemData::from_xlib(self.p_display, self.screen, self.window as c_ulong)
                }
                WindowSystem::Xcb => WindowSystemData::from_xcb(
                    self.p_display,
                    self.screen,
                    NonZero::new(self.window as u32).expect("Window handle is null"),
                ),
                WindowSystem::None | WindowSystem::Headless => {
                    panic!("Unsupported window system {:?}", self.window_system)
                }
            }
        }
    }
}

/// [WindowSystemData::from_app_kit](styro_rhi::WindowSystemData::from_app_kit)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styWindowSystemDataFromAppKit(
    p_window: *mut c_void,
) -> StyWindowSystemData {
    StyWindowSystemData {
        window_system: WindowSystem::AppKit,
        p_display: ptr::null_mut(),
        screen: 0,
        window: p_window as u64,
        instance: 0,
    }
}

/// [WindowSystemData::from_ui_kit](styro_rhi::WindowSystemData::from_ui_kit)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styWindowSystemDataFromUiKit(
    p_window: *mut c_void,
) -> StyWindowSystemData {
    StyWindowSystemData {
        window_system: WindowSystem::UiKit,
        p_display: ptr::null_mut(),
        screen: 0,
        window: p_window as u64,
        instance: 0,
    }
}

/// [WindowSystemData::from_win32](styro_rhi::WindowSystemData::from_win32)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styWindowSystemDataFromWin32(
    hwnd: isize,
    hinstance: isize,
) -> StyWindowSystemData {
    StyWindowSystemData {
        window_system: WindowSystem::Windows,
        p_display: ptr::null_mut(),
        screen: 0,
        window: hwnd as u64,
        instance: hinstance as u64,
    }
}

/// [WindowSystemData::from_wayland](styro_rhi::WindowSystemData::from_wayland)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styWindowSystemDataFromWayland(
    p_display: *mut c_void,
    p_window: *mut c_void,
) -> StyWindowSystemData {
    StyWindowSystemData {
        window_system: WindowSystem::Wayland,
        p_display,
        screen: 0,
        window: p_window as u64,
        instance: 0,
    }
}

/// [WindowSystemData::from_xlib](styro_rhi::WindowSystemData::from_xlib)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styWindowSystemDataFromXlib(
    p_display: *mut c_void,
    screen: i32,
    window: u64,
) -> StyWindowSystemData {
    StyWindowSystemData {
        window_system: WindowSystem::Xlib,
        p_display,
        screen,
        window,
        instance: 0,
    }
}

/// [WindowSystemData::from_xcb](styro_rhi::WindowSystemData::from_xcb)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styWindowSystemDataFromXcb(
    p_display: *mut c_void,
    screen: i32,
    window: u32,
) -> StyWindowSystemData {
    StyWindowSystemData {
        window_system: WindowSystem::Xcb,
        p_display,
        screen,
        window: u64::from(window),
        instance: 0,
    }
}
