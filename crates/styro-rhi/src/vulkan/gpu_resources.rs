use std::cell::Cell;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::RwLock;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;

use ash::VkResult;
use ash::vk;
use ash::vk::TaggedStructure as _;
use vk_mem::Alloc;

use super::device::DeviceHandles;

use crate::*;

pub(super) struct GpuResources {
    handle_counter: AtomicU64,
    pub(super) buffers: HashMap<u64, Buffer>,
    pub(super) images: HashMap<u64, Image>,
    device: Arc<DeviceHandles>,
    sampler_cache: RwLock<HashMap<SamplerInfo, vk::Sampler>>,
    pub(super) image_initializer: ImageInitializer,
}

/// Tracks images that still have to be transitioned from the undefined to the general layout
///
/// Images created between two submissions belong to the same generation. The next submission initializes them
/// in a batch of its own that signals `semaphore` with the generation, and every submission waits for the latest
/// signaled generation. Hence an image is always initialized before any submitted work can access it. The generation
/// is then incremented.
pub(super) struct ImageInitializer {
    /// Generation assigned to newly created images
    ///
    /// Only advances when a submission initializes images, so `generation - 1` is the last signaled value.
    pub generation: u64,
    /// Handles of the images of the current generation (i.e., uninit images)
    pub pending: Vec<u64>,
    /// Timeline semaphore signaled with a generation once its images are initialized
    pub semaphore: vk::Semaphore,
}

unsafe impl Send for GpuResources {}
unsafe impl Sync for GpuResources {}

impl GpuResources {
    pub fn new(device: Arc<DeviceHandles>) -> VkResult<Self> {
        let semaphore = unsafe {
            let mut type_info = vk::SemaphoreTypeCreateInfo::default()
                .semaphore_type(vk::SemaphoreType::TIMELINE)
                .initial_value(0);
            let create_info = vk::SemaphoreCreateInfo::default().push(&mut type_info);
            device.inner.create_semaphore(&create_info, None)?
        };

        Ok(Self {
            handle_counter: AtomicU64::new(1),
            device,
            buffers: HashMap::new(),
            images: HashMap::new(),
            sampler_cache: RwLock::new(HashMap::new()),
            image_initializer: ImageInitializer {
                generation: 1,
                pending: Vec::new(),
                semaphore,
            },
        })
    }

    /// Take &self and use separate locking just in case. Cache samplers
    /// since they are immutable and can be reused. They should also be relatively cheap to have and we can
    /// drop them all at once. Probably don't care enough about this path to use LRU or pruning strategies.
    pub(super) fn get_or_create_sampler(&self, info: &SamplerInfo) -> vk::Sampler {
        let lock = self.sampler_cache.read().unwrap();

        if let Some(sampler) = lock.get(info) {
            *sampler
        } else {
            drop(lock);
            let mut lock = self.sampler_cache.write().unwrap();

            unsafe {
                let sampler = self
                    .device
                    .inner
                    .create_sampler(&info.to_vk(), None)
                    .unwrap();

                lock.insert(*info, sampler);

                sampler
            }
        }
    }

    pub(super) fn write_sampler_descriptor(
        &self,
        desc: &SamplerInfo,
        addr: &mut SamplerDescriptor,
    ) {
        let device = &self.device;
        let descriptor_heap = &device.descriptor_heap;

        unsafe {
            let descriptor = [vk::HostAddressRangeEXT::default()
                .address(bytemuck::cast_slice_mut(&mut addr.inner))];

            let samplers = [desc.to_vk()];

            descriptor_heap
                .as_ref()
                .expect("Descriptor heap feature is not enabled.")
                .write_sampler_descriptors(&samplers, &descriptor)
                .unwrap();
        }
    }

    pub(super) fn write_image_descriptor(
        &self,
        image: GpuImage,
        ty: vk::DescriptorType,
        addr: &mut ImageDescriptor,
    ) {
        let image = self.get_image(image);

        let device = &self.device;
        let descriptor_heap = &device.descriptor_heap;
        let _props = &device.descriptor_heap_props;
        unsafe {
            let resource = [vk::ResourceDescriptorInfoEXT::default().ty(ty).data(
                vk::ResourceDescriptorDataEXT {
                    p_image: &vk::ImageDescriptorInfoEXT {
                        p_view: &vk::ImageViewCreateInfo::default()
                            .view_type(image.desc.ty.into())
                            .format(image.desc.format.into())
                            .image(image.inner)
                            .subresource_range(vk::ImageSubresourceRange {
                                aspect_mask: vk::ImageAspectFlags::COLOR,
                                base_mip_level: 0,
                                level_count: image.desc.mip_count,
                                base_array_layer: 0,
                                layer_count: image.desc.layer_count,
                            }),
                        layout: vk::ImageLayout::GENERAL,
                        ..Default::default()
                    },
                },
            )];
            let descriptor = [vk::HostAddressRangeEXT::default()
                .address(bytemuck::cast_slice_mut(&mut addr.inner))];
            descriptor_heap
                .as_ref()
                .expect("Descriptor heap feature is not enabled.")
                .write_resource_descriptors(&resource, &descriptor)
                .unwrap();
        }
    }

    pub fn ptr_to_buffer(&self, ptr: GpuPtr) -> &Buffer {
        match self.buffers.get(&ptr.handle) {
            Some(buffer) => buffer,
            None => panic!("GpuPtr does not refer to a live buffer"),
        }
    }

    pub fn get_image(&self, image: GpuImage) -> &Image {
        match self.images.get(&image.handle) {
            Some(image) => image,
            None => panic!("GpuImage does not refer to a live image"),
        }
    }

    pub(super) fn next_handle(&self) -> u64 {
        self.handle_counter.fetch_add(1, Ordering::Relaxed)
    }

    pub(super) fn create_buffer(&mut self, desc: &BufferInfo) -> GpuPtr {
        let buffer = Buffer::new(Arc::clone(&self.device), desc).unwrap();

        let handle = self.next_handle();

        let size = buffer.size as u32;
        self.buffers.insert(handle, buffer);

        GpuPtr {
            handle,
            offset: 0,
            size,
        }
    }

    pub(super) fn create_image(&mut self, desc: &ImageInfo) -> GpuImage {
        let image = Image::new(
            Arc::clone(&self.device),
            desc,
            self.image_initializer.generation,
        );
        let image = self.insert_image(image);
        self.image_initializer.pending.push(image.handle);
        image
    }

    /// Take the images of the current generation and advance to the next one
    ///
    /// Returns the generation value to signal once the images are initialized, or `None` if there are
    /// no images to initialize, in which case the generation stays the same.
    pub(super) fn take_pending_images(
        &mut self,
    ) -> Option<(u64, Vec<(vk::Image, vk::ImageAspectFlags)>)> {
        // No images to init
        if self.image_initializer.pending.is_empty() {
            return None;
        }

        let generation = self.image_initializer.generation;
        self.image_initializer.generation += 1;

        let pending = std::mem::take(&mut self.image_initializer.pending);
        let images = pending
            .into_iter()
            .map(|handle| {
                let image = &self.images[&handle];
                debug_assert_eq!(image.generation, generation);
                (image.inner, aspect_mask(image.desc.format))
            })
            .collect();
        Some((generation, images))
    }

    /// Value of the image initialization semaphore after all initializations submitted so far
    pub(super) fn last_init_generation(&self) -> u64 {
        self.image_initializer.generation - 1
    }

    pub(super) fn insert_image(&mut self, image: Image) -> GpuImage {
        let handle = self.next_handle();
        let desc = image.desc;
        self.images.insert(handle, image);

        GpuImage { handle, desc }
    }

    pub(super) fn free_buffer(&mut self, ptr: GpuPtr) {
        match self.buffers.remove(&ptr.handle) {
            Some(buffer) => buffer.free_resources(&self.device),
            None => panic!("Double free."),
        }
    }

    pub(super) fn free_image(&mut self, image: GpuImage) {
        let handle = image.handle;
        match self.images.remove(&handle) {
            Some(image) if image.is_swapchain_image() => {
                panic!("Swapchain images should not be passed to destroy_image()")
            }
            Some(image) => {
                // An image destroyed before its first submission no longer needs to be initialized
                if image.generation == self.image_initializer.generation {
                    self.image_initializer.pending.retain(|&h| h != handle);
                }
                image.free_resources(&self.device)
            }
            None => panic!("Double free."),
        }
    }

    pub fn insert_swapchain_image(&mut self, image: Image) -> GpuImage {
        debug_assert!(image.is_swapchain_image());
        self.insert_image(image)
    }

    /// Free a swapchain image. Null and already freed handles are ignored.
    pub fn free_swapchain_image(&mut self, image: GpuImage) {
        if let Some(image) = self.images.remove(&image.handle) {
            image.free_resources(&self.device);
        }
    }
}

impl Drop for GpuResources {
    fn drop(&mut self) {
        unsafe {
            self.device.inner.device_wait_idle().unwrap();

            for (_, buffer) in self.buffers.drain() {
                buffer.free_resources(&self.device);
            }
            for (_, image) in self.images.drain() {
                image.free_resources(&self.device);
            }

            for (_, sampler) in self.sampler_cache.write().unwrap().drain() {
                self.device.inner.destroy_sampler(sampler, None);
            }

            self.device
                .inner
                .destroy_semaphore(self.image_initializer.semaphore, None);
        }
    }
}

impl BufferUsage {
    fn usage(&self) -> vk::BufferUsageFlags {
        match self {
            BufferUsage::DescriptorHeap => vk::BufferUsageFlags::DESCRIPTOR_HEAP_EXT,
            _ => {
                vk::BufferUsageFlags::INDEX_BUFFER
                    | vk::BufferUsageFlags::INDIRECT_BUFFER
                    | vk::BufferUsageFlags::STORAGE_BUFFER
                    | vk::BufferUsageFlags::UNIFORM_BUFFER
            }
        }
    }
}

impl Memory {
    fn vma_options(&self) -> vk_mem::AllocationCreateInfo {
        match self {
            Memory::Upload => vk_mem::AllocationCreateInfo {
                usage: vk_mem::MemoryUsage::Auto,
                flags: vk_mem::AllocationCreateFlags::HOST_ACCESS_SEQUENTIAL_WRITE,
                ..Default::default()
            },
            Memory::GpuOnly => vk_mem::AllocationCreateInfo {
                usage: vk_mem::MemoryUsage::AutoPreferDevice,
                ..Default::default()
            },
            Memory::Cached => vk_mem::AllocationCreateInfo {
                usage: vk_mem::MemoryUsage::Auto,
                flags: vk_mem::AllocationCreateFlags::HOST_ACCESS_RANDOM,
                ..Default::default()
            },
        }
    }
}

pub(super) struct Buffer {
    pub inner: vk::Buffer,
    pub(super) allocation: vk_mem::Allocation,
    size: u64,
    pub _ty: BufferUsage,
    pub(super) mapped_ptr: Option<*mut u8>,
}

impl Buffer {
    pub fn new(device: Arc<DeviceHandles>, desc: &BufferInfo) -> VkResult<Self> {
        unsafe {
            let size = desc.size;
            let buffer_usage = desc.usage;

            let buffer_info = vk::BufferCreateInfo::default()
                // HMMMM
                .sharing_mode(vk::SharingMode::EXCLUSIVE)
                .size(size)
                .usage(
                    buffer_usage.usage()
                        | vk::BufferUsageFlags::SHADER_DEVICE_ADDRESS
                        | vk::BufferUsageFlags::TRANSFER_SRC
                        | vk::BufferUsageFlags::TRANSFER_DST,
                );

            let allocation_info = desc.memory.vma_options();

            let (buffer, mut allocation) = device
                .allocator
                .create_buffer(&buffer_info, &allocation_info)?;

            let mapped_ptr = if let Memory::GpuOnly = desc.memory {
                None
            } else {
                Some(device.allocator.map_memory(&mut allocation).unwrap())
            };

            Ok(Self {
                inner: buffer,
                allocation,
                size: size,
                _ty: buffer_usage,
                mapped_ptr,
            })
        }
    }

    pub fn len(&self) -> u64 {
        self.size
    }

    pub fn free_resources(mut self, device: &DeviceHandles) {
        unsafe {
            if let Some(_) = self.mapped_ptr {
                device.allocator.unmap_memory(&mut self.allocation);
            }

            device
                .allocator
                .destroy_buffer(self.inner, &mut self.allocation);
        }
    }
}

impl ImageInfo {
    fn sample_count(&self) -> vk::SampleCountFlags {
        self.sample_count.into()
    }
}

fn image_usage(
    usage: &ImageUsage,
    format: &Format,
    features: vk::FormatFeatureFlags2,
) -> vk::ImageUsageFlags {
    let supports_depth_stencil =
        features.contains(vk::FormatFeatureFlags2::DEPTH_STENCIL_ATTACHMENT);
    let supports_color_attachment = features.contains(vk::FormatFeatureFlags2::COLOR_ATTACHMENT);
    let supports_shader_read = features.contains(vk::FormatFeatureFlags2::SAMPLED_IMAGE);
    let supports_shader_write = features.contains(vk::FormatFeatureFlags2::STORAGE_IMAGE);
    let supports_transfer_to = features.contains(vk::FormatFeatureFlags2::TRANSFER_DST);
    let supports_transfer_from = features.contains(vk::FormatFeatureFlags2::TRANSFER_SRC);

    let is_depth_format = format.is_depth_format() && supports_depth_stencil;
    let is_stencil_format = format.is_stencil_format() && supports_depth_stencil;
    let is_color_format = !(is_depth_format || is_stencil_format) && supports_color_attachment;
    let attachment_format = if is_depth_format | is_stencil_format {
        vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT
    } else if is_color_format {
        vk::ImageUsageFlags::COLOR_ATTACHMENT | vk::ImageUsageFlags::INPUT_ATTACHMENT
    } else {
        vk::ImageUsageFlags::empty()
    };
    let mut transfer_usages = vk::ImageUsageFlags::empty();
    if supports_transfer_to {
        transfer_usages |= vk::ImageUsageFlags::TRANSFER_DST;
    }
    if supports_transfer_from {
        transfer_usages |= vk::ImageUsageFlags::TRANSFER_SRC;
    }
    let mut shader_usages = vk::ImageUsageFlags::empty();
    if supports_shader_read {
        shader_usages |= vk::ImageUsageFlags::SAMPLED;
    }
    if supports_shader_write {
        shader_usages |= vk::ImageUsageFlags::STORAGE;
    }

    match usage {
        ImageUsage::General => shader_usages | transfer_usages | attachment_format,
        ImageUsage::TransientAttachment => {
            attachment_format
                | vk::ImageUsageFlags::INPUT_ATTACHMENT
                | vk::ImageUsageFlags::TRANSIENT_ATTACHMENT
        }
    }
}

pub(super) struct AllocatedImageData {
    pub allocation: vk_mem::Allocation,
}

pub(super) struct SwapchainImageData {
    pub idx: u32,
    pub submit_wait: Cell<vk::Semaphore>,
    pub submit_signal_present_wait: Cell<vk::Semaphore>,
}

pub(super) enum ImageData {
    Allocated(AllocatedImageData),
    Swapchain(SwapchainImageData),
}

pub(super) struct Image {
    pub inner: vk::Image,
    pub view: Option<vk::ImageView>,
    pub desc: ImageInfo,
    pub data: ImageData,
    /// Generation of the submission that transitions the image from the undefined to the general layout
    ///
    /// Swapchain images are transitioned every frame instead and use 0.
    pub generation: u64,
}

/// Every aspect of an image with the given format
pub(super) fn aspect_mask(format: Format) -> vk::ImageAspectFlags {
    let mut aspect = vk::ImageAspectFlags::empty();
    if format.is_depth_format() {
        aspect |= vk::ImageAspectFlags::DEPTH;
    }
    if format.is_stencil_format() {
        aspect |= vk::ImageAspectFlags::STENCIL;
    }
    if aspect.is_empty() {
        vk::ImageAspectFlags::COLOR
    } else {
        aspect
    }
}

impl Image {
    /// Create an image with the given description
    ///
    /// The image starts in the undefined layout and must be initialized by the submission of `generation`.
    pub fn new(device: Arc<DeviceHandles>, description: &ImageInfo, generation: u64) -> Self {
        unsafe {
            let layout = vk::ImageLayout::UNDEFINED;
            let features = device.format_features.get(&description.format).unwrap();
            let usage = image_usage(&description.usage, &description.format, *features);
            if usage.is_empty() {
                panic!(
                    "Image format {:?} is not supported by the implementation.",
                    description.format
                );
            }
            let image_info = vk::ImageCreateInfo::default()
                .image_type(description.ty.into())
                .format(description.format.into())
                .extent(vk::Extent3D {
                    width: description.dimensions[0],
                    height: description.dimensions[1],
                    depth: description.dimensions[2],
                })
                .mip_levels(description.mip_count)
                .array_layers(description.layer_count)
                .samples(description.sample_count())
                .tiling(vk::ImageTiling::OPTIMAL)
                .usage(usage)
                .sharing_mode(vk::SharingMode::EXCLUSIVE)
                .initial_layout(layout);

            let allocation_info = vk_mem::AllocationCreateInfo {
                usage: vk_mem::MemoryUsage::Auto,
                preferred_flags: if matches!(description.usage, ImageUsage::TransientAttachment) {
                    vk::MemoryPropertyFlags::LAZILY_ALLOCATED
                } else {
                    vk::MemoryPropertyFlags::empty()
                },
                ..Default::default()
            };

            let (image, allocation) = device
                .allocator
                .create_image(&image_info, &allocation_info)
                .unwrap();

            // Attachments always need a view. Without descriptor heaps, basically everything needs a view.
            // We don't know what will be used as an attachment, so we just eagerly create a view, but it
            // is also possible to create them lazily.
            let view = {
                let image_aspect_flags = aspect_mask(description.format);

                Some(
                    device
                        .inner
                        .create_image_view(
                            &vk::ImageViewCreateInfo::default()
                                .view_type(description.ty.into())
                                .format(description.format.into())
                                .image(image)
                                .subresource_range(vk::ImageSubresourceRange {
                                    aspect_mask: image_aspect_flags,
                                    base_mip_level: 0,
                                    level_count: description.mip_count,
                                    base_array_layer: 0,
                                    layer_count: description.layer_count,
                                }),
                            None,
                        )
                        .unwrap(),
                )
            };
            let data = AllocatedImageData { allocation };

            Self {
                inner: image,
                view,
                desc: description.clone(),
                data: ImageData::Allocated(data),
                generation,
            }
        }
    }

    pub fn is_swapchain_image(&self) -> bool {
        matches!(self.data, ImageData::Swapchain(_))
    }

    pub fn free_resources(mut self, device: &DeviceHandles) {
        unsafe {
            if let Some(view) = self.view {
                device.inner.destroy_image_view(view, None);
            }

            if let ImageData::Allocated(data) = &mut self.data {
                device
                    .allocator
                    .destroy_image(self.inner, &mut data.allocation);
            }
        }
    }
}
