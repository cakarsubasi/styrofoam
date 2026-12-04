# styrofoam render hardware interface

A topologically compact hardware abstraction layer on top of Vulkan inspired by Sebbi's [No Graphics API](https://www.sebastianaaltonen.com/blog/no-graphics-api) post (and quite a few of his tweets even before that). Core API is complete but is subject to change.

### Features
- Vulkan 1.4 as a base without any legacy functionality. 
	- Device addresses are the only way of accessing buffers. Buffer usages and other memory allocation details have been removed. No more vertex buffers or vertex attributes.
	- Image view and sampler objects have been removed and the only descriptor types are sampled images, storage images, and samplers.
	- Dynamic rendering is the only path. No render passes or framebuffer objects.
	- Simplified synchronization. Semaphores for straightforward gpu->cpu or cross-queue cooperation and barriers with vastly simplified arguments.
- API has been optimized for "compactness". ~175 lines for a triangle versus ~600 in Vulkan 1.3 and ~1000 Vulkan 1.0.
	- Obscure/rarely used features of Vulkan have been left out to reduce clutter.
	- Operations that logically follow have been collocated for the common use case. Directly create pipelines from bytecode (i.e., no more shader modules). Sane defaults for dynamic states are set at the beginning of render passes. Draw commands take push data and index buffers directly, and so on.
	- Sane default values for most initialization structs.
- Unified image layouts.
	- On most hardware (excluding AMD on Windows), image layout transitions have been vastly simplified, requiring only a single transition to initialize an image. You can easily do this using a pre-initialization pass.
### Support
Although I initially only planned to support a very narrow range of hardware, since I also got an Apple laptop, I tried supporting any hardware that is not [clearly unreasonable](https://github.com/libsdl-org/SDL/issues/12652#issuecomment-2755770682). The simplified version is that you need an Nvidia 2000-series or an AMD 6000-series or newer GPU.

You also **MUST** have resizable BAR turned on, else you will encounter likely very poor performance or significant allocation failures.

|                                    | Core | Descriptor Heaps | Unified Image Layouts | Mesh Shaders | Dynamic Blend State |
| ---------------------------------- | ---- | ---------------- | --------------------- | ------------ | ------------------- |
| Apple KosmicKrisp                  | ✅    | ❌^3              | ✅                     | ✅            | ❌^4                 |
| Apple MoltenVK (M1+)               | ⚠️^1 | ❌                | ❌                     | ❌            | ❌                   |
| Wayland RADV RDNA2                 | ✅    | ⚠️^2             | ✅                     | ✅            | ✅                   |
| Wayland RADV RDNA3+                | ✅    | ✅                | ✅                     | ✅            | ✅                   |
| Wayland Nvidia Proprietary Turing+ | ✅    | ✅                | ✅                     | ✅            | ✅                   |
| AMDPRO RDNA2                       | ✅    | ⚠️^2             | ❌                     | ✅            | ✅                   |
| AMDPRO RDNA3+                      | ✅    | ✅                | ❌^3                   | ✅            | ✅                   |
| Windows Nvidia Proprietary Turing+ | ✅    | ✅                | ✅                     | ✅            | ✅                   |

1. MoltenVK is a non-compliant driver and may have unexpected issues
2. Although RDNA2 does support the VK_EXT_descriptor_heap extension, they require 64 byte descriptions (likely due to the 8-SGPR format for loading image descriptors). 
3. Might change in the future
4. TBDR hardware has programmable blending but requires linking blend state to the pipeline. Vulkan has an extension (VK_KHR_pipeline_library, and others) that might allow abstracting over this for a uniform API but this isn't supported by KosmicKrisp at the moment.
Untested: AMD GFX10 or older (might work on Mesa, don't expect anything on Windows). Intel Arc (should be OK on Linux, expect very broken on Windows), NVK (maybe in a few years). Android (due to device manufacturers being notoriously terrible at shipping functional Vulkan drivers and the fact that these drivers nearly never get updated meaning that a large number of GPUs that can theoretically support this feature set not supporting it, I have deliberately made the choice not to offer Android support in this.)

Note that on Wayland, windows will not appear until they are drawn to. 

### Getting Started
1. Install the Vulkan SDK from LunarG's website. https://vulkan.lunarg.com/sdk/home (The SDK is needed as it contains the slangc shader compiler. In MacOS, it also contains the KosmicKrisp drivers.). 2
2. . Install Rust (you can do so here: https://rust-lang.org/learn/get-started/) or update it if it is below version 1.100.
3. Add styro-rhi as a path dependency. No crates.io version is available due to `ash` running a 2 year old version (and I don't want to publish a fork of it).

For validation information, open the Vulkan configurator (vkconfig-gui), check "Configure System Vulkan Layers" under Vulkan Layers Configuration, and then select "Validation" underneath. You will almost certainly also want to enable Synchronization validation. The API is generally designed to limit the amount of incorrect API usage, and will panic on easily detected incorrect usage. However, there are likely a ton of very particular cases that I haven't accounted for and there are likely many latent bugs.

For GPU debugging, I recommend using Nvidia Nsight. RenderDoc might not work as it is missing support for some extensions.

### Compiling Shaders
Only Slang shading language is supported (although it should be possible to use other shading languages excluding wgsl).

Compilation arguments depend on whether legacy bindless or descriptor heaps are being used. For legacy bindless, use the following arguments:
```bash
slangc path/to/shader.slang -o path/to/output.spv \
	-target spirv \
	-fvk-use-entrypoint-name
```

```powershell
slangc path/to/shader.slang -o path/to/output.spv `
	-target spirv `
	-fvk-use-entrypoint-name
```

For descriptor heaps, use the following arguments:
```bash
slangc path/to/shader.slang -o path/to/output.spv \
	-target spirv \
	-fvk-use-entrypoint-name \
	-capability SPV_EXT_descriptor_heap \
    -capability SPV_KHR_untyped_pointers \
    -spirv-resource-heap-stride 32 \
    -spirv-sampler-heap-stride 32
```

```powershell
slangc path/to/shader.slang -o path/to/output.spv `
	-target spirv `
	-fvk-use-entrypoint-name `
	-capability SPV_EXT_descriptor_heap `
    -capability SPV_KHR_untyped_pointers `
    -spirv-resource-heap-stride 32 `
    -spirv-sampler-heap-stride 32
```

You might need to pass in additional arguments depending on the specific shader features you are using.

You can find detailed usage examples within the crates/styro-rhi/examples directory.

### Future Work

Smaller features that I am likely to use:
- Allocators.
- Specialization constants.
- Support for multiple queues and queue types.

Large functionality:
- Ray tracing API.
