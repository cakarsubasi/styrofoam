use std::cell::Cell;
use std::ffi::CString;
use std::sync::Arc;
use std::sync::RwLock;

use ash::VkResult;
use ash::khr;
use ash::vk;

use super::gpu_resources::GpuResources;
use super::gpu_resources::Image;
use super::gpu_resources::ImageData;
use crate::Error;
use crate::GpuImage;
use crate::ImageInfo;
use crate::ImageType;
use crate::ImageUsage;
use crate::SwapchainInfo;
use crate::SwapchainRHI;
use crate::WindowSystemData;

use super::device::DeviceHandles;

pub(super) struct Surface {
    pub inner: vk::SurfaceKHR,
    //surface_format: vk::SurfaceFormatKHR,
    //surface_resolution: vk::Extent2D,
    pub surface_loader: khr::surface::Instance,
}

impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            self.surface_loader.destroy_surface(self.inner, None);
        }
    }
}

struct SwapchainHandle {
    device: Arc<DeviceHandles>,
    swapchain: vk::SwapchainKHR,
    swapchain_loader: khr::swapchain::Device,
    extent: vk::Extent2D,
}

impl Drop for SwapchainHandle {
    fn drop(&mut self) {
        unsafe {
            self.device.inner.device_wait_idle().unwrap();

            self.swapchain_loader
                .destroy_swapchain(self.swapchain, None);
        }
    }
}

/// Opaque handle to a swapchain object
///
/// A swapchain makes it possible to present rendering outputs to a surface.
/// See [module level documentation](crate::window) for details.
pub struct Swapchain {
    // device data
    device: Arc<DeviceHandles>,
    heap: Arc<RwLock<GpuResources>>,
    // swapchain data
    inner: SwapchainHandle,
    // surface associated with this swapchain
    surface: Surface,
    info: SwapchainInfo,
    resources: PresentationResources,
    frame_index: u64,
    present_queue: vk::Queue,
}

impl SwapchainRHI for Swapchain {
    fn acquire_next_image(&mut self) -> Result<GpuImage, Error> {
        let frame_index = self.frame_index;
        let frame_idx = frame_index as usize % self.resources.maximum_frames_in_flight();

        let acquire_semaphore = self.resources.acquire_semaphores[frame_idx];

        unsafe {
            let acquire_info = vk::AcquireNextImageInfoKHR::default()
                .device_mask(1)
                .swapchain(self.inner.swapchain)
                .timeout(u64::MAX)
                .semaphore(acquire_semaphore);

            let (image_idx, _) = match self
                .inner
                .swapchain_loader
                .acquire_next_image2(&acquire_info)
            {
                Ok(res) => res,
                Err(_) => {
                    //let _ = self.recreate()?;
                    return Err(Error::SwapchainOutOfDate);
                }
            };

            let submit_semaphore = self.resources.submit_semaphores[image_idx as usize];

            let heap = self.heap.read().unwrap();

            let swapchain_image_ptr = self.resources.image_handles[image_idx as usize];

            let swapchain_image = heap.get_image(swapchain_image_ptr);

            assert!(
                swapchain_image.is_swapchain_image(),
                "Descriptor heap is corrupt!"
            );

            if let ImageData::Swapchain(data) = &swapchain_image.data {
                // Epic racy tearing writes
                data.submit_signal_present_wait.set(submit_semaphore);
                data.submit_wait.set(acquire_semaphore);
            }

            self.frame_index += 1;

            Ok(swapchain_image_ptr)
        }
    }

    fn present(&mut self, swapchain_image: GpuImage) -> Result<(), Error> {
        let heap = self.heap.read().unwrap();

        let swapchain_image = heap.get_image(swapchain_image);

        assert!(
            swapchain_image.is_swapchain_image(),
            "Descriptor heap is corrupt!"
        );

        let result = if let ImageData::Swapchain(data) = &swapchain_image.data {
            let queue = self.present_queue;

            let swapchains = [self.inner.swapchain];
            let wait_semaphores = [data.submit_signal_present_wait.get()];
            let indices = [data.idx];
            let present_info = vk::PresentInfoKHR::default()
                .swapchains(&swapchains)
                .wait_semaphores(&wait_semaphores)
                .image_indices(&indices);
            unsafe {
                self.inner
                    .swapchain_loader
                    .queue_present(queue, &present_info)
            }
        } else {
            unreachable!()
        };
        drop(heap);

        // Ignore "suboptimal" swapchains
        result.map(|_| ()).map_err(|err| err.into())
    }

    fn recreate_swapchain(&mut self, info: &SwapchainInfo) -> Result<(), Error> {
        self.recreate(info).map_err(|err| err.into())
    }
}

struct PresentationResources {
    acquire_semaphores: Vec<vk::Semaphore>, // frames_in_flight
    submit_semaphores: Vec<vk::Semaphore>,  // swapchain_size
    image_handles: Vec<GpuImage>,
}

impl PresentationResources {
    fn new() -> Self {
        PresentationResources {
            acquire_semaphores: vec![],
            submit_semaphores: vec![],
            image_handles: vec![],
        }
    }
}

impl PresentationResources {
    fn maximum_frames_in_flight(&self) -> usize {
        self.acquire_semaphores.len()
    }

    //fn swapchain_size(&self) -> usize {
    //    self.image_handles.len()
    //}
}

fn valid_extent(
    surface_caps: &vk::SurfaceCapabilitiesKHR,
    limits: &vk::PhysicalDeviceLimits,
    extent: vk::Extent2D,
) -> Option<vk::Extent2D> {
    let max_h = u32::min(
        limits.max_image_dimension2_d,
        surface_caps.max_image_extent.height,
    );
    let max_w = u32::min(
        limits.max_image_dimension2_d,
        surface_caps.max_image_extent.width,
    );
    let min_h = u32::max(1, surface_caps.min_image_extent.height);
    let min_w = u32::max(1, surface_caps.min_image_extent.width);

    if max_h >= extent.height
        && min_h <= extent.height
        && max_w >= extent.width
        && min_w <= extent.width
    {
        Some(extent)
    } else {
        None
    }
}

impl Swapchain {
    pub(super) unsafe fn new(
        device: Arc<DeviceHandles>,
        heap: Arc<RwLock<GpuResources>>,
        window: &WindowSystemData,
        present_queue: vk::Queue,
        info: &SwapchainInfo,
    ) -> Result<Swapchain, vk::Result> {
        let WindowSystemData {
            display_handle,
            window_handle,
        } = window;

        unsafe {
            let surface = device
                .instance
                .create_surface(*display_handle, *window_handle);

            Self::create_swapchain(
                device,
                surface,
                heap,
                vk::SwapchainKHR::null(),
                present_queue,
                info,
            )
        }
    }

    pub(crate) fn recreate(&mut self, info: &SwapchainInfo) -> VkResult<()> {
        let swapchain = Self::create_or_recreate_swapchain(
            &self.inner.swapchain_loader,
            Arc::clone(&self.device),
            &self.surface,
            self.inner.swapchain,
            &info,
        )?;
        self.info = *info;
        self.inner = swapchain;
        self.recreate_resources()
    }

    fn create_or_recreate_swapchain(
        swapchain_loader: &khr::swapchain::Device,
        device: Arc<DeviceHandles>,
        surface: &Surface,
        old_swapchain: vk::SwapchainKHR,
        info: &SwapchainInfo,
    ) -> Result<SwapchainHandle, vk::Result> {
        let surface_loader = &surface.surface_loader;

        // Surface extent might have changed
        let surface_caps = unsafe {
            surface_loader
                .get_physical_device_surface_capabilities(device.pdevice, surface.inner)?
        };

        // Preferred extent is always required on Wayland. On other platforms, the extent might be
        // configurable, where we would use a valid preferred extent or fixed, in which case, we would
        // just use the actual surface extent.
        let preferred_extent = vk::Extent2D {
            width: info.preferred_extent[0],
            height: info.preferred_extent[1],
        };

        let extent = valid_extent(&surface_caps, &device.limits, preferred_extent)
            .or(valid_extent(
                &surface_caps,
                &device.limits,
                surface_caps.current_extent,
            ))
            .ok_or(ash::vk::Result::ERROR_NOT_PERMITTED)?;

        let present_modes = unsafe {
            surface_loader
                .get_physical_device_surface_present_modes(device.pdevice, surface.inner)?
        };

        let present_mode = if present_modes.contains(&vk::PresentModeKHR::MAILBOX) {
            vk::PresentModeKHR::MAILBOX
        } else {
            vk::PresentModeKHR::FIFO
        };

        let min_image_count = std::cmp::max(info.size + 1, surface_caps.min_image_count);
        let min_image_count = std::cmp::min(min_image_count, surface_caps.max_image_count);

        let swapchain_create_info = vk::SwapchainCreateInfoKHR::default()
            .surface(surface.inner)
            .image_extent(extent)
            .image_format(info.surface_format.format.into())
            .image_color_space(info.surface_format.color_space.into())
            .image_usage(
                vk::ImageUsageFlags::TRANSFER_DST
                    | vk::ImageUsageFlags::TRANSFER_SRC
                    | vk::ImageUsageFlags::COLOR_ATTACHMENT,
            )
            .image_sharing_mode(vk::SharingMode::EXCLUSIVE)
            .pre_transform(surface_caps.current_transform)
            .composite_alpha(vk::CompositeAlphaFlagsKHR::OPAQUE) // PRE_MULTIPLIED is funky
            .image_array_layers(1)
            .min_image_count(min_image_count)
            .present_mode(present_mode)
            .clipped(true)
            .old_swapchain(old_swapchain);

        let new_swapchain =
            unsafe { swapchain_loader.create_swapchain(&swapchain_create_info, None) };

        new_swapchain.map(|swapchain| SwapchainHandle {
            device,
            swapchain,
            swapchain_loader: swapchain_loader.clone(),
            extent,
        })
    }

    unsafe fn create_swapchain(
        device: Arc<DeviceHandles>,
        surface: Surface,
        heap: Arc<RwLock<GpuResources>>,
        swapchain: vk::SwapchainKHR,
        present_queue: vk::Queue,
        info: &SwapchainInfo,
    ) -> Result<Swapchain, vk::Result> {
        let swapchain_loader =
            khr::swapchain::Device::load(&device.instance.instance, &device.inner);

        let swapchain = Self::create_or_recreate_swapchain(
            &swapchain_loader,
            Arc::clone(&device),
            &surface,
            swapchain,
            info,
        )?;

        let mut swapchain = Swapchain {
            device,
            heap,
            surface,
            inner: swapchain,
            resources: PresentationResources::new(),
            frame_index: 0,
            info: *info,
            present_queue,
        };

        swapchain.recreate_resources()?;

        Ok(swapchain)
    }

    fn recreate_resources(&mut self) -> Result<(), vk::Result> {
        self.destroy_resources();
        // `current_extent` can't be used here: it is 0xFFFFFFFF on Wayland
        let dimensions = [self.inner.extent.width, self.inner.extent.height, 1];
        unsafe {
            let device = &self.device;
            let mut heap = self.heap.write().unwrap();

            let swapchain_images = self
                .inner
                .swapchain_loader
                .get_swapchain_images(self.inner.swapchain)?;

            let swapchain_images = swapchain_images
                .into_iter()
                .enumerate()
                .map(|(idx, image)| {
                    let view = device.inner.create_image_view(
                        &vk::ImageViewCreateInfo::default()
                            .view_type(vk::ImageViewType::TYPE_2D)
                            .format(self.info.surface_format.format.into())
                            .image(image)
                            .subresource_range(vk::ImageSubresourceRange {
                                aspect_mask: vk::ImageAspectFlags::COLOR,
                                base_mip_level: 0,
                                level_count: 1,
                                base_array_layer: 0,
                                layer_count: 1,
                            }),
                        None,
                    )?;
                    Ok(Image {
                        inner: image,
                        view: Some(view),
                        desc: ImageInfo {
                            ty: ImageType::Type2D,
                            dimensions,
                            mip_count: 1,
                            layer_count: 1,
                            sample_count: crate::SampleCount::X1,
                            format: self.info.surface_format.format,
                            usage: ImageUsage::General,
                        },
                        data: ImageData::Swapchain(super::gpu_resources::SwapchainImageData {
                            idx: idx as u32,
                            submit_wait: Cell::new(vk::Semaphore::null()),
                            submit_signal_present_wait: Cell::new(vk::Semaphore::null()),
                        }),
                        // Transitioned in begin_presenting every frame instead
                        generation: 0,
                    })
                })
                .collect::<VkResult<Vec<Image>>>()?;

            for (idx, image) in swapchain_images.iter().enumerate() {
                let name = CString::new(format!("Swapchain Image {idx}")).unwrap();
                device.set_object_name(image.inner, &name);
            }

            let acquire_semaphores = (0..self.info.size)
                .map(|_| {
                    device
                        .inner
                        .create_semaphore(&vk::SemaphoreCreateInfo::default(), None)
                })
                .collect::<VkResult<Vec<_>>>()?;
            let submit_semaphores = (0..swapchain_images.len())
                .map(|_| {
                    device
                        .inner
                        .create_semaphore(&vk::SemaphoreCreateInfo::default(), None)
                })
                .collect::<VkResult<Vec<_>>>()?;

            for (idx, semaphore) in acquire_semaphores.iter().enumerate() {
                let name = CString::new(format!("Swapchain acquire semaphore {idx}")).unwrap();
                device.set_object_name(*semaphore, &name);
            }
            for (idx, semaphore) in submit_semaphores.iter().enumerate() {
                let name = CString::new(format!("Swapchain submit semaphore {idx}")).unwrap();
                device.set_object_name(*semaphore, &name);
            }

            let image_handles = swapchain_images
                .into_iter()
                .map(|image| heap.insert_swapchain_image(image))
                .collect();

            let resources = PresentationResources {
                acquire_semaphores,
                submit_semaphores,
                image_handles,
            };

            self.resources = resources;
        }

        Ok(())
    }

    fn destroy_resources(&mut self) {
        unsafe {
            self.device.inner.device_wait_idle().unwrap();

            for semaphore in &self.resources.acquire_semaphores {
                self.device.inner.destroy_semaphore(*semaphore, None);
            }

            for semaphore in &self.resources.submit_semaphores {
                self.device.inner.destroy_semaphore(*semaphore, None);
            }

            if !self.resources.image_handles.is_empty() {
                let mut heap = self.heap.write().unwrap();
                for ptr in &self.resources.image_handles {
                    heap.free_swapchain_image(*ptr);
                }
            }
        }
    }
}

impl Drop for Swapchain {
    fn drop(&mut self) {
        self.destroy_resources();
    }
}
