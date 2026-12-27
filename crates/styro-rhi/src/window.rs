//! # Window System Integration
//!
//! Every platform has its own platform specific way of creating presentable surfaces
//! and interacting with them. This module provides both surfaces and swapchains under
//! a single [Swapchain] abstraction. In addition, swapchain management has been
//! simplified. Swapchain synchronization is performed automatically and the callers
//! only need to ensure ensure that they do not perform more concurrent presentation
//! operations than the swapchain size, which can trivially be be done as seen in the example.
//! Suboptimal surfaces are also handled automatically although it is recommended to pause
//! rendering during a resize to prevent exccessive recreation of swapchain images.
//!
//! # Example
//! ```
//! let swapchain = device.create_swapchain(
//!     &graphics_queue,
//!     &unsafe { WindowSystemData::from_raw_handles(raw_display_handle, raw_window_handle) },
//!     &SwapchainInfo {
//!         size: FRAMES_IN_FLIGHT as u32,
//!         format: Format::R8G8B8A8_Srgb,
//!         color_space: ColorSpace::SrgbNonlinear,
//!     },
//! );
//!
//! let frame_semaphore = device.create_semaphore(0);
//! let mut next_frame = 1;
//! loop {
//!     if next_frame > FRAMES_IN_FLIGHT {
//!         frame_semaphore.wait(next_frame - FRAMES_IN_FLIGHT);
//!     }
//!
//!     let swapchain_image = swapchain.acquire_next_image().unwrap();
//!
//!     let mut command_buffer = graphics_queue.begin_recording(next_frame % FRAMES_IN_FLIGHT);
//!     command_buffer.begin_presenting(swapchain_image);
//!
//!     // Perform rendering commands here
//!
//!     command_buffer.signal_after(Stage::BOTTOM_OF_PIPE, frame_semaphore, next_frame);
//!
//!     graphics_queue.submit(&[command_buffer]).unwrap();
//!     swapchain.present(swapchain_image).unwrap();
//!
//!     next_frame += 1;
//! }
//! ```
//!
//! # Notes
//! Although a surface and a swapchain are distinct entities, they are associated in
//! enough ways that we fully encapsulate the surface within the swapchain. Most
//! notably, a surface **must** be live for the lifetime of a swapchain and a surface
//! can only be associated with a single swapchain at any time.

use std::{
    ffi::{c_ulong, c_void},
    num::NonZero,
    ptr::NonNull,
};

use raw_window_handle::{RawDisplayHandle, RawWindowHandle};

use crate::{Error, Format, GpuImage, Queue, QueueRHI};

/// The window system type
///
/// Since different window systems require different extensions, this is used to
/// ensure to load the correct extension during device initialization.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub enum WindowSystem {
    /// No window system. No extensions will be loaded. Most swapchain related
    /// functionality will panic.
    None = 0,
    /// AppKit window system. Found on Apple platforms.
    AppKit = 1,
    /// UiKit window system. Found on Apple platforms.
    UiKit = 2,
    /// Windows window system. Found on Microsoft Windows platforms.
    Windows = 3,
    /// Xlib window system. Found on Linux platforms.
    Xlib = 4,
    /// Xcb window system. Found on Linux platforms.
    Xcb = 5,
    /// Wayland window system. Found on Linux platforms.
    Wayland = 6,
    /// A headless surface. Not supported at the moment.
    Headless = 7,
}

impl From<RawDisplayHandle> for WindowSystem {
    fn from(value: RawDisplayHandle) -> Self {
        match value {
            RawDisplayHandle::UiKit(_) => Self::UiKit,
            RawDisplayHandle::AppKit(_) => Self::AppKit,
            RawDisplayHandle::Xlib(_) => Self::Xlib,
            RawDisplayHandle::Xcb(_) => Self::Xcb,
            RawDisplayHandle::Wayland(_) => Self::Wayland,
            RawDisplayHandle::Windows(_) => Self::Windows,
            _ => Self::None,
        }
    }
}

/// Opaque type for window system data
#[derive(Debug, Clone, Copy)]
pub struct WindowSystemData {
    pub(crate) display_handle: RawDisplayHandle,
    pub(crate) window_handle: RawWindowHandle,
}

impl WindowSystemData {
    /// Create a WindowSystemData object from given raw handles
    ///
    /// # Safety
    /// `display_handle` and `window_handle` need to be valid handles and the OS specific
    /// objects associated with them need to be live for the duration of any Swapchain
    /// created from this WindowSystemData.
    ///
    /// Different platforms may also have their own additional rules on how these handles
    /// may be used.
    pub unsafe fn from_raw_handles(
        display_handle: RawDisplayHandle,
        window_handle: RawWindowHandle,
    ) -> Self {
        Self {
            display_handle,
            window_handle,
        }
    }

    /// Create a WindowSystemData object on an AppKit platform.
    pub unsafe fn from_app_kit(ns_view: NonNull<c_void>) -> Self {
        let display_handle =
            RawDisplayHandle::AppKit(raw_window_handle::AppKitDisplayHandle::new());
        let window_handle =
            RawWindowHandle::AppKit(raw_window_handle::AppKitWindowHandle::new(ns_view));

        unsafe { Self::from_raw_handles(display_handle, window_handle) }
    }

    /// Create a WindowSystemData object on a UiKit platform.
    pub unsafe fn from_ui_kit(ui_view: NonNull<c_void>) -> Self {
        let display_handle = RawDisplayHandle::UiKit(raw_window_handle::UiKitDisplayHandle::new());
        let window_handle =
            RawWindowHandle::UiKit(raw_window_handle::UiKitWindowHandle::new(ui_view));

        unsafe { Self::from_raw_handles(display_handle, window_handle) }
    }

    /// Create a WindowSystemData object on a Win32 platform.
    pub unsafe fn from_win32(hwnd: NonZero<isize>, hinstance: NonZero<isize>) -> Self {
        let display_handle =
            RawDisplayHandle::Windows(raw_window_handle::WindowsDisplayHandle::new());

        let mut window_handle = raw_window_handle::Win32WindowHandle::new(hwnd);
        window_handle.hinstance = Some(hinstance);
        let window_handle = RawWindowHandle::Win32(window_handle);

        unsafe { Self::from_raw_handles(display_handle, window_handle) }
    }

    /// Create a WindowSystemData object on a WinRT platform.
    pub unsafe fn from_winrt(core_window: NonNull<c_void>) -> Self {
        let display_handle =
            RawDisplayHandle::Windows(raw_window_handle::WindowsDisplayHandle::new());
        let window_handle =
            RawWindowHandle::WinRt(raw_window_handle::WinRtWindowHandle::new(core_window));

        unsafe { Self::from_raw_handles(display_handle, window_handle) }
    }

    /// Create a WindowSystemData object on a Wayland platform.
    pub unsafe fn from_wayland(display_ptr: NonNull<c_void>, surface_ptr: NonNull<c_void>) -> Self {
        let display_handle =
            RawDisplayHandle::Wayland(raw_window_handle::WaylandDisplayHandle::new(display_ptr));
        let window_handle =
            RawWindowHandle::Wayland(raw_window_handle::WaylandWindowHandle::new(surface_ptr));

        unsafe { Self::from_raw_handles(display_handle, window_handle) }
    }

    /// Create a WindowSystemData object on an Xlib platform.
    pub unsafe fn from_xlib(
        display_ptr: *mut c_void,
        screen_id: i32,
        window_handle: c_ulong,
    ) -> Self {
        let display_handle = NonNull::new(display_ptr);

        let display_handle = RawDisplayHandle::Xlib(raw_window_handle::XlibDisplayHandle::new(
            display_handle,
            screen_id,
        ));
        let window_handle =
            RawWindowHandle::Xlib(raw_window_handle::XlibWindowHandle::new(window_handle));

        unsafe { Self::from_raw_handles(display_handle, window_handle) }
    }

    /// Create a WindowSystemData object on an Xcb platform.
    pub unsafe fn from_xcb(
        display_connection_ptr: *mut c_void,
        screen_id: i32,
        window_handle: NonZero<u32>,
    ) -> Self {
        let display_handle = NonNull::new(display_connection_ptr);

        let display_handle = RawDisplayHandle::Xcb(raw_window_handle::XcbDisplayHandle::new(
            display_handle,
            screen_id,
        ));
        let window_handle =
            RawWindowHandle::Xcb(raw_window_handle::XcbWindowHandle::new(window_handle));

        unsafe { Self::from_raw_handles(display_handle, window_handle) }
    }

    #[allow(unused)]
    pub unsafe fn from_android(window_handle: NonNull<c_void>) -> Self {
        panic!(
            "One day, hardware vendors releasing on Android will manage to ship functional
            drivers which makes modern Vulkan on android usable. That day is not today."
        )
    }
}

/// Supported color space of the presentation engine
#[non_exhaustive]
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub enum ColorSpace {
    /// ITU-R Rec. 709 primaries with 2.2 Gamma. Supported everywhere.
    SrgbNonlinear,
    /// "P3 D65". SMPTE EG 432-1 with 6500K white point. HDR displays only.
    DisplayP3NonLinear,
    /// SMPTE EG 432-1 with 6300K white point. HDR displays only.
    DCIP3NonLinear,
    /// ITU-R Recommendation BT.2020 with 6500K white point. HDR displays only.
    BT2020Linear,
}

/// Surface format
///
/// A swapchain must be created with a combination returned by [SwapchainDeviceRHI::enumerate_surface_formats]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SurfaceFormat {
    pub format: Format,
    pub color_space: ColorSpace,
}

/// Swapchain creation info.
///
/// # Valid usage
/// - size should be at least 1.
// TODO: should probably expose these somehow
/// - size should not be greater than the maximum swapchain size.
/// - format should be a supported swapchain format.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwapchainInfo {
    /// Maximum number of active images. Usually should be your maximum frames in flight.
    ///
    /// This is not the same thing as the backing images the swapchain has, as typically
    /// there should be more images available than there being actively presented to
    /// avoid stalling the rendering.
    pub size: u32,
    /// Swapchain format
    pub format: Format,
    /// Swapchain color space
    pub color_space: ColorSpace,
    /// Preferred extent
    ///
    /// Certain platforms such as Wayland determine surface extents based on swapchain extent
    /// rather than having it be an inherent property of the window. This value should usually
    /// be set to whatever current extent your window has. In other platforms
    pub preferred_extent: [u32; 2],
}

/// Device level functions for Swapchain functionality
pub trait SwapchainDeviceRHI {
    type Swapchain: SwapchainRHI;
    type Queue: QueueRHI;

    ///Enumerate supported surface formats for this window
    ///
    /// One of the formats returned from this must be passed to [Self::create_swapchain].
    ///
    /// # Valid usage:
    /// - A swapchain for the given `surface` must not already exist.
    fn enumerate_surface_formats(&self, surface: &WindowSystemData) -> Vec<SurfaceFormat>;

    /// Create a swapchain and a surface
    ///
    /// # Valid usage
    /// - Device must be created with a [WindowSystem] that is not None.
    /// - Queue must support presentation. Graphics queues always support presentation.
    /// - [WindowSystemData] must be valid and correspond to the same window system
    /// which the device was created with.
    /// - [SwapchainInfo] must be valid.
    /// - Multiple swapchains must not be created with the same WindowSystemData.
    ///
    /// # Lifetime notes
    /// The swapchain and surface share a lifetime
    fn create_swapchain(
        &self,
        queue: &Queue,
        window: &WindowSystemData,
        info: &SwapchainInfo,
    ) -> Result<Self::Swapchain, Error>;
}

/// Command buffer level functions for swapchain functionality
pub trait SwapchainCommandRHI {
    /// Prepare the swapchain image for presentation
    ///
    /// # Valid usage
    /// - `swapchain_image` must be previously acquired from a call to [SwapchainRHI::acquire_next_image]
    /// - Must only be called one-time during command buffer recording for a given `swapchain_image.
    fn begin_presenting(&mut self, swapchain_image: GpuImage);
}

/// Swapchain functions
pub trait SwapchainRHI {
    /// Recreate swapchain and swapchain resources
    ///
    /// The swapchain may become outdated as a result of e.g. a window resize. Under such circumstances,
    /// [SwapchainRHI::acquire_next_image] and [SwapchainRHI::present] will return [Error::SwapchainOutOfDate].
    /// This function should then be called before presenting.
    ///
    /// # Valid usage
    /// - [SwapchainInfo] must be valid.
    fn recreate_swapchain(&mut self, info: &SwapchainInfo) -> Result<(), Error>;

    /// Retrieve the opaque handle of the next available presentable image
    ///
    /// # Valid usage
    /// - This function must not be called more times than [SwapchainRHI::present] plus
    /// the size of the swapchain.
    /// - All swapchain images acquired from this function must eventually be presented.
    fn acquire_next_image(&mut self) -> Result<GpuImage, Error>;

    /// Queue a presentation task for the previously acquired swapchain image
    ///
    /// # Valid usage
    /// - `swapchain_image` must be previously acquired from a call to [SwapchainRHI::acquire_next_image]
    /// - `swapchain_image` must not have a pending presentation operation
    fn present(&mut self, swapchain_image: GpuImage) -> Result<(), Error>;
}
