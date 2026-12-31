
This library does not follow semantic versioning (at least for now).

## v0.3.3
- Most `DeviceRHI` functions now take `&self` instead of `&mut self`
- (Breaking) Removed `type GpuPtr;` from `DeviceRHI` and `CommandRHI`
- (Breaking) Moved the modules of `GpuImage` and `GpuPtr`
- (Breaking) Merged `format` and `color_space` in `SwapchainInfo`

## v0.3.2
- Added `CommandRHI::set_scissor` to dynamically set scissor state.
- Guard against out of bounds writes to the descriptor sets.
- Baked blend state is no longer ignored.
- Device now uses a pipeline cache.
- `CommandRHI::barrier` now covers write-after-write hazards.

## v0.3.1
- (Breaking) Removed `unified_image_layouts` feature from `DeviceFeatures`. It is now always assumed to exist. Devices that do not support it take a performance penalty.
- (Breaking) Remove `Stage::Resolve`. It was unused. 

## v0.3.0
- Unified image layouts: all layout transitions have been removed and images are automatically initialized.
- Split buffer and image objects. Buffers are now represented with `GpuPtr` and images are represented with `GpuImage`. Transfer functions have also received appropriate helper structs to refer to image regions and subresources.
- Remove push descriptors in favor of descriptor indexing. This means that both legacy and modern paths are easier to abstract over.
- Add C API (styro-rhi-c). 
- Add `lib_internals` feature to grab backing objects of API handles.
