use styro_rhi::{GpuImage, GpuPtr, ImageCopyRegion};

/// [GpuPtr::null](styro_rhi::GpuPtr::null)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styGpuPtrNull() -> GpuPtr {
    GpuPtr::null()
}

/// [GpuPtr::is_null](styro_rhi::GpuPtr::is_null)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styGpuPtrIsNull(buffer: GpuPtr) -> bool {
    buffer.is_null()
}

/// [GpuImage::null](styro_rhi::GpuImage::null)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styGpuImageNull() -> GpuImage {
    GpuImage::null()
}

/// [GpuImage::is_null](styro_rhi::GpuImage::is_null)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styGpuImageIsNull(image: GpuImage) -> bool {
    image.is_null()
}

/// [GpuImage::full_region](styro_rhi::GpuImage::full_region)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styGpuImageFullRegion(image: GpuImage) -> ImageCopyRegion {
    image.full_region()
}

/// [GpuImage::crop](styro_rhi::GpuImage::crop)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styGpuImageCrop(
    image: GpuImage,
    p_offset: *const u32,
    p_extent: *const u32,
) -> ImageCopyRegion {
    unsafe {
        let offset = p_offset.cast::<[u32; 3]>().read();
        let extent = p_extent.cast::<[u32; 3]>().read();
        image.crop(offset, extent)
    }
}

/// [ImageCopyRegion::is_within_bounds](styro_rhi::ImageCopyRegion::is_within_bounds)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styImageCopyRegionIsWithinBounds(
    p_region: *const ImageCopyRegion,
) -> bool {
    unsafe { (*p_region).is_within_bounds() }
}

/// [ImageCopyRegion::mip_level](styro_rhi::ImageCopyRegion::mip_level)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn styImageCopyRegionMipLevel(
    region: ImageCopyRegion,
    mip: u32,
) -> ImageCopyRegion {
    region.mip_level(mip)
}
