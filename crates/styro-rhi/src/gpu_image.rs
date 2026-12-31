use ash::vk;

use crate::*;

/// Handle to an image resource
///
/// Create with [DeviceRHI::create_image].
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct GpuImage {
    pub(super) handle: u64,
    pub(super) desc: ImageInfo,
}

pub const ALL_MIPS: u32 = vk::REMAINING_MIP_LEVELS;
pub const ALL_LAYERS: u32 = vk::REMAINING_ARRAY_LAYERS;

impl GpuImage {
    /// Create an invalid image handle
    pub fn null() -> Self {
        Self {
            handle: 0,
            desc: ImageInfo::default(),
        }
    }

    /// Returns `true` if this image handle is invalid
    pub fn is_null(&self) -> bool {
        self.handle == 0
    }

    /// The description the image was created with
    pub fn info(&self) -> &ImageInfo {
        &self.desc
    }

    /// Dimensions of the image
    pub fn dimensions(&self) -> UVec3 {
        self.desc.dimensions
    }

    /// Copy region covering all layers of the first mip level
    pub fn full_region(self) -> ImageCopyRegion {
        self.crop([0, 0, 0], self.desc.dimensions)
    }

    /// Copy region of the first mip level starting at `offset` with size `extent`, covering all layers
    pub fn crop(self, offset: UVec3, extent: UVec3) -> ImageCopyRegion {
        ImageCopyRegion {
            image: self,
            offset,
            extent,
            mip: 0,
            base_layer: 0,
            layer_count: ALL_LAYERS,
        }
    }
}

/// A region of a single mip level of an image
///
/// Used by transfer commands involving images.
///
/// # Valid usage
/// - `mip` must be less than the mip count of `image`
/// - `offset + extent` must not exceed the dimensions of the mip level in any axis
/// - `base_layer` must be less than the layer count of `image`
/// - `layer_count` must either be [ALL_LAYERS] or be greater than 0 with `base_layer + layer_count` not
///   exceeding the layer count of `image`
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ImageCopyRegion {
    pub image: GpuImage,
    /// Offset in texels of the mip level
    pub offset: UVec3,
    /// Size in texels of the mip level
    pub extent: UVec3,
    pub mip: u32,
    pub base_layer: u32,
    pub layer_count: u32,
}

/// Replace a "remaining" count with the actual count and check that the range is within `total`
fn resolve_count(base: u32, count: u32, remaining: u32, total: u32) -> Option<u32> {
    let count = if count == remaining {
        total.checked_sub(base)?
    } else {
        count
    };
    let end = base.checked_add(count)?;
    (count > 0 && end <= total).then_some(count)
}

impl ImageCopyRegion {
    /// Check that the region lies within the bounds of its image
    pub fn is_within_bounds(&self) -> bool {
        let desc = &self.image.desc;
        if self.mip >= desc.mip_count || self.resolved_layer_count().is_none() {
            return false;
        }
        (0..3).all(|i| {
            let mip_dimension = (desc.dimensions[i] >> self.mip).max(1);
            self.offset[i]
                .checked_add(self.extent[i])
                .is_some_and(|end| end <= mip_dimension)
        })
    }

    /// Get the same region in the specified mip level
    ///
    /// `offset` and `extent` are not rescaled.
    pub fn mip_level(self, mip: u32) -> Self {
        Self { mip, ..self }
    }

    fn resolved_layer_count(&self) -> Option<u32> {
        resolve_count(
            self.base_layer,
            self.layer_count,
            ALL_LAYERS,
            self.image.desc.layer_count,
        )
    }

    /// Number of layers in the region. Panics if they are out of bounds for the image.
    pub(super) fn vk_layer_count(&self) -> u32 {
        self.resolved_layer_count()
            .expect("Layer range is out of bounds for the image.")
    }

    pub(super) fn vk_offset(&self) -> vk::Offset3D {
        vk::Offset3D {
            x: self.offset[0] as i32,
            y: self.offset[1] as i32,
            z: self.offset[2] as i32,
        }
    }

    /// Exclusive upper corner of the region
    pub(super) fn vk_end_offset(&self) -> vk::Offset3D {
        vk::Offset3D {
            x: (self.offset[0] + self.extent[0]) as i32,
            y: (self.offset[1] + self.extent[1]) as i32,
            z: (self.offset[2] + self.extent[2]) as i32,
        }
    }

    pub(super) fn vk_extent(&self) -> vk::Extent3D {
        vk::Extent3D {
            width: self.extent[0],
            height: self.extent[1],
            depth: self.extent[2],
        }
    }

    pub(super) fn vk_subresource_layers(&self) -> vk::ImageSubresourceLayers {
        vk::ImageSubresourceLayers::default()
            .aspect_mask(vk::ImageAspectFlags::COLOR)
            .mip_level(self.mip)
            .base_array_layer(self.base_layer)
            .layer_count(self.vk_layer_count())
    }
}

impl From<GpuImage> for ImageCopyRegion {
    fn from(image: GpuImage) -> Self {
        image.full_region()
    }
}
