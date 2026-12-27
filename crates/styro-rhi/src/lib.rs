/// Debugging
pub mod debug;
/// format is so bloated, it gets its own module
mod format;
/// Querying physical devices and device creation
pub mod instance;
/// Descriptor heap helpers
pub mod util;
/// The Vulkan backend
mod vulkan;
/// Window system integration
pub mod window;

use std::ffi::CStr;

pub use vulkan::command::{CommandBuffer, Pipeline};
pub use vulkan::conversions::InvalidSampleCount;
pub use vulkan::device::Device;
pub use vulkan::gpu_ptr::GpuPtr;
pub use vulkan::image::{ALL_LAYERS, ALL_MIPS, GpuImage, ImageCopyRegion};
pub use vulkan::queue::Queue;
pub use vulkan::semaphore::Semaphore;
pub use vulkan::swapchain::Swapchain;

pub use format::Format;

/// Re-export ash just in case
pub use ash;

pub use instance::*;
pub use window::*;

pub use ash::util::read_spv;

pub mod traits {
    pub use crate::CommandRHI;
    pub use crate::DeviceRHI;
    pub use crate::QueueRHI;

    pub use crate::debug::*;
}

/// The error type for fallible operations
///
/// The RHI attempts to minimize the number of errors that you may wish to care about. However, this list
/// is likely to grow in the future. Particularly, out of memory errors are currently not reported.
#[non_exhaustive]
#[derive(Debug, Clone, Copy)]
pub enum Error {
    /// The physical or logical device has been lost
    ///
    /// Device loss can happen due to a wide variety of reasons ranging from "the GPU was physically removed
    /// from the system" to shader timeouts, to descriptor abuse among other implementation specific things.
    ///
    /// When device loss occurs, all device derived state should be considered corrupt and the user should
    /// free all existing handles (including buffers and images) and then recreate the device. Any operation
    /// after device loss that is not freeing device handles should be considered potentially undefined.
    DeviceLost,
    /// The surface has been lost
    ///
    /// This can happen due to the backing window being killed. In such a scenario, all presentation operations
    /// are going to fail and the swapchain should be dropped and recreated.
    SurfaceLost,
    /// The swapchain is out of date or potentially suboptimal for the surface
    ///
    /// Returned in some platforms when the surface size changes and presentation from the swapchain is no longer
    /// possible. [SwapchainRHI::recreate_swapchain] should be called to reconfigure the swapchain.
    SwapchainOutOfDate,
    /// An error from the backing implementation is reported
    ///
    /// This should hopefully not happen, and probably indicates a bug in the RHI. Might still be useful to check
    /// the [Vulkan documentation](https://docs.vulkan.org/refpages/latest/refpages/source/VkResult.html).
    OtherError(i32),
}

/// Comparison operator for depth, stencil, and sampler operations
///
/// Comparison operators are used for:
/// - Sampler depth compare operation. See [SamplerInfo]
/// - Stencil test. See [StencilInfo]
/// - Depth test. See [DepthStencilInfo]
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CompareOp {
    /// Comparison evaluates `false`
    Never = 0,
    /// Comparison evaluates `reference < test`
    Less = 1,
    /// Comparison evaluates `reference = test`
    Equal = 2,
    /// Comparison evaluates `reference ≤ test`
    LessOrEqual = 3,
    /// Comparison evaluates `reference > test`
    Greater = 4,
    /// Comparison evaluates `reference ≠ test`
    NotEqual = 5,
    /// Comparison evaluates `reference ≥ test`
    GreaterOrEqual = 6,
    /// Comparison evaluates `true`
    Always = 7,
}

/// Stencil operator
///
/// Specifies what happens to the stencil when the conditions for `fail_op`, `pass_op`, and `depth_fail_op` are met.
/// See [StencilInfo].
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum StencilOp {
    /// Keeps the current value
    Keep = 0,
    /// Value is set to `0`
    Zero = 1,
    /// Value is set to `reference`
    Replace = 2,
    /// Increments the current value clamping to the largest representable unsigned value
    IncrementAndClamp = 3,
    /// Decrements the current value clamping to `0`
    DecrementAndClamp = 4,
    /// Bitwise-inverts the current value
    Invert = 5,
    /// Increments the current value wrapping around to `0` when the largest unsigned value would be exceeded
    IncrementAndWrap = 6,
    /// Decrements the current value wrapping around to the largest unsigned value when the value would go below `0`
    DecrementAndWrap = 7,
}

/// Stencil operation state
///
/// The stencil test compares the fragments in the depth to a reference value provided in
/// `reference` using the operation in `compare_op`. The render pass must have a depth and stencil attachment
/// for this struct to be meaningful, else the stencil test is skipped.
///
/// The stencil test can be dynamically enabled using [CommandRHI::set_depth_stencil_state].
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StencilInfo {
    /// Comparison operator used for the stencil test
    pub compare_op: CompareOp,
    /// Operation to perform on samples that fail the stencil test
    pub fail_op: StencilOp,
    /// Operation to perform on samples that pass the depth test and stencil test
    pub pass_op: StencilOp,
    /// Operation to perform on samples that pass the stencil tast but fail the depth test
    pub depth_fail_op: StencilOp,
    /// Reference value used for the comparison
    pub reference: u32,
    /// The bits participating in the stencil test
    pub read_mask: u32,
    /// The bits that are updated as a result of the stencil test
    pub write_mask: u32,
}
impl Default for StencilInfo {
    fn default() -> Self {
        Self {
            compare_op: CompareOp::Always,
            fail_op: StencilOp::Keep,
            pass_op: StencilOp::Keep,
            depth_fail_op: StencilOp::Keep,
            reference: 0,
            read_mask: u32::MAX,
            write_mask: u32::MAX,
        }
    }
}

/// Depth and stencil operation state
///
/// The depth test compares the depth value of each fragment in a shader to the value stored in the depth attachment
/// (if there is one), the write is skipped if the fragment fails the depth test. The render pass must have a depth
/// attachment for this struct to be meaningful, else the depth test is skipped.
///
/// The depth and stencil tests can be dynamically enabled using [CommandRHI::set_depth_stencil_state].
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct DepthStencilInfo {
    /// Whether depth testing is performed
    pub depth_read: bool,
    /// Whether passing fragments will write to depth
    pub depth_write: bool,
    /// Compare operation
    pub depth_test: CompareOp,
    /// The constant value added to the depth of each fragment
    pub depth_bias: f32,
    /// The constant value multiplied with the depth of each fragment
    pub depth_bias_slope_factor: f32,
    /// The maximum or minimum depth bias of a fragment
    pub depth_bias_clamp: f32,
    /// Stencil operation state for front facing polygons
    pub stencil_front: StencilInfo,
    /// Stencil operation state for back facing polygons
    pub stencil_back: StencilInfo,
}
impl Default for DepthStencilInfo {
    fn default() -> Self {
        Self {
            depth_read: true,
            depth_write: true,
            depth_test: CompareOp::Less,
            depth_bias: 0.0,
            depth_bias_slope_factor: 0.0,
            depth_bias_clamp: 0.0,
            stencil_front: Default::default(),
            stencil_back: Default::default(),
        }
    }
}

/// Framebuffer blending operation
///
/// The blend state can be dynamically set using [CommandRHI::set_blend_state]. Alternatively, it can be
/// baked into a [Pipeline] object with [DeviceRHI::create_graphics_pipeline].
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BlendOp {
    /// The source and destination fragments are multiplied with their color factor and added.
    ///
    /// `src.rgb * src_color_factor + dst.rgb * dst_color_factor` `src.a * src_alpha_factor + dst.a * dst_alpha_factor`
    Add = 0,
    /// The source and destination fragments are multiplied with their color factor. The destination value is
    /// subtracted from the source value.
    ///
    /// `src.rgb * src_color_factor - dst.rgb * dst_color_factor` `src.a * src_alpha_factor - dst.a * dst_alpha_factor`
    Subtract = 1,
    /// The source and destination fragments are multiplied with their color factor. The source value is subtracted
    /// from the destination value.
    ///
    /// `dst.rgb * dst_color_factor - src.rgb * src_color_factor` `dst.a * dst_alpha_factor - src.a * src_alpha_factor`
    ReverseSubtract = 2,
    /// The minimum of each channel between the source and destination fragments are chosen. Color factors are ignored.
    ///
    /// `min(src.r, dst.r), min(src.g, dst.g), min(src.b, dst.b)` `min(src.a, dst.a)`
    Min = 3,
    /// The maximum of each channel between the source and destination fragments are chosen. Color factors are ignored.
    ///
    /// `max(src.r, dst.r), max(src.g, dst.g), max(src.b, dst.b)` `max(src.a, dst.a)`
    Max = 4,
}

/// Blend factors
///
/// Blend factors are multiplied with the attachment and the fragments before being stored. See [BlendInfo].
///
/// The blend state can be dynamically set using [CommandRHI::set_blend_state]. Alternatively, it can be
/// baked into a [Pipeline] object with [DeviceRHI::create_graphics_pipeline].
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BlendFactor {
    /// `(0, 0, 0)` `0`
    Zero = 0,
    /// `(1, 1, 1)` `1`
    One = 1,
    /// `src0.rgb` `src0.a`
    SrcColor = 2,
    /// `1 - src0.rgb` `1 - src0.a`
    OneMinusSrcColor = 3,
    /// `dst0.rgb` `dst0.a`
    DstColor = 4,
    /// `1 - dst0.rgb` `1 - dst0.a`
    OneMinusDstColor = 5,
    /// `src0.aaa` `src0.a`
    SrcAlpha = 6,
    /// `1 - src0.aaa` `1 - src0.a`
    OneMinusSrcAlpha = 7,
    /// `dst0.aaa` `dst0.a`
    DstAlpha = 8,
    /// `1 . dst0.aaa` `dst0.a`
    OneMinusDstAlpha = 9,
}

/// Blend state
///
/// After a fragment shader, blending can be performed to determine what will be written to the color
/// attachments.
///
/// The blend state can be dynamically set using [CommandRHI::set_blend_state]. Alternatively, it can be
/// baked into a [Pipeline] object with [DeviceRHI::create_graphics_pipeline].
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BlendInfo {
    pub color_op: BlendOp,
    pub src_color_factor: BlendFactor,
    pub dst_color_factor: BlendFactor,
    pub alpha_op: BlendOp,
    pub src_alpha_factor: BlendFactor,
    pub dst_alpha_factor: BlendFactor,
}

/// Attachment load operation
///
/// Determines what happens to the contents of an attachment in the beginning of a subpass. See [RenderingInfo].
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LoadOp {
    /// Load the previous contents of the image
    Load = 0,
    /// Set the contents of the image to a uniform value
    Clear = 1,
    /// The previous contents of the image are unspecified
    ///
    /// On mobile GPUs with tile based deferred rendering, this can serve as a hint to prevent the GPU
    /// from unnecessarily clearing tile memory saving bandwidth in the process.
    DontCare = 2,
    /// Image contents are not accessed
    ///
    /// This is similar to [LoadOp::DontCare] in that the image contents within the render area are
    /// "poison", however unlike [LoadOp::DontCare], this does not count as a read operation for
    /// synchronization.
    None = 1000400000,
}

/// Attachment store operation
///
/// Determines what happens to the contents of an attachment at the end of a subpass. See [Attachment] and [RenderingInfo].
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum StoreOp {
    /// Write the result of the render pass into the image
    Store = 0,
    /// The contents of the image are unspecified
    ///
    /// This counts as a write operation.
    ///
    /// On mobile GPUs with tile based deferred rendering, this can serve as a hint to prevent the GPU
    /// from unnecessarily flushing tile memory saving bandwidth in the process.
    DontCare = 1,
    /// The contents of the image are unchanged
    ///
    /// This is similar to [StoreOp::DontCare] but guarantees no writes are actually performed. This is relevant
    /// for example when you wish to simultaneously do a read or a write to the image which would normally have to
    /// synchronize with the render pass operation.
    None = 1000301000,
}

/// Attachment clear value
///
/// See [Attachment] and [RenderingInfo].
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub enum Clear {
    /// Specifies clear value for a color attachment
    Color(f32, f32, f32, f32),
    /// Specifies clear value for the depth-stencil attachment
    DepthStencil(f32, u32),
}

/// Attachment information
///
/// An output attachment is an image that is written to in the fragment stage of a graphics pipeline. An input attachment
/// is an image that may be loaded at the beginning of the fragment stage that is written to as an output attachment in
/// an earlier subpass during rendering.
///
/// # Valid usage
/// - `image` must refer to an image or a swapchain image resource.
/// - `image` must be a valid handle for the duration of the render pass which uses this attachment.
/// - If `load_op` is [LoadOp::DontCare], the contents of the image should not be accessed during
/// the render pass.
/// - If the attachment is a color attachment and `load_op` is [LoadOp::Load], then `clear_value` must be
/// [Clear::Color]. If the attachment is a depth or stencil attachment and `load_op` is [LoadOp::Load], then
/// `clear_value` must be [Clear::DepthStencil].
/// - If the `resolve` attachment is not null, it must be a valid color attachment and `image` must be a color
/// attachment created with a sample count greater than 1.
/// - All other color and depth attachments given to a render pass must have the same sample count.
#[derive(Debug, Clone, Copy)]
pub struct Attachment {
    /// Attachment image resource
    pub image: GpuImage,
    /// Attachment load operation
    pub load_op: LoadOp,
    /// Attachment store operation
    pub store_op: StoreOp,
    /// Attachment clear value
    pub clear_value: Clear,
    /// Resolve attachment resource
    pub resolve: GpuImage,
}
impl Default for Attachment {
    fn default() -> Self {
        Self {
            image: GpuImage::null(),
            load_op: LoadOp::Clear,
            store_op: StoreOp::Store,
            clear_value: Clear::Color(0.0, 0.0, 0.0, 1.0),
            resolve: GpuImage::null(),
        }
    }
}

/// Rendering information for a dynamic render pass
///
/// See [CommandRHI::begin_rendering].
#[derive(Debug, Default, Clone, Copy)]
pub struct RenderingInfo<'a> {
    /// Color output attachments
    pub color_attachments: &'a [Attachment],
    /// The depth attachment for the depth test
    pub depth_attachment: Option<Attachment>,
    /// The stencil attachment for the stencil test
    pub stencil_attachment: Option<Attachment>,
}

/// Primitive topology
///
/// Specifies how each vertex shader invocation gets interpreted.
///
/// See [RasterDescription] and [DeviceRHI::create_graphics_pipeline].
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Topology {
    /// Specifies separate points
    PointList = 0,
    /// Each pair of vertices describe a line component
    LineList = 1,
    /// Successive vertices describe a continuous line
    LineStrip = 2,
    /// Each set of three vertices describe a triangle
    TriangleList = 3,
    /// Each vertex and the following two vertices describe a triangle
    TriangleStrip = 4,
    /// Triangles are formed around a single common vertex
    TriangleFan = 5,
}

/// Front face and triangle cull mode
///
/// See [RasterDescription] and [DeviceRHI::create_graphics_pipeline]
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Cull {
    /// Triangles have a counter-clockwise order, cull the back face
    CCW,
    /// Triangles have a clockwise order, cull the back face
    CW,
    /// Cull both faces
    BOTH,
    /// Cull neither face
    ///
    /// Note that this implies that the vertex shader will get executed twice per vertex.
    NONE,
}

/// Number of samples per pixel for multisampled images
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum SampleCount {
    /// 1 sample (no multisampling)
    #[default]
    X1,
    /// 2 samples
    X2,
    /// 4 samples
    X4,
    /// 8 samples
    X8,
}

/// Creation info for a raster based graphics pipeline
///
/// See [DeviceRHI::create_graphics_pipeline] and [DeviceRHI::create_meshlet_pipeline].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RasterInfo<'a> {
    /// Primitive topology used by the pipeline
    pub topology: Topology,
    /// Cull mode used by the pipeline
    pub cull: Cull,
    /// Resolve samples used by the pipeline
    pub samples: SampleCount,
    /// Whether alpha to coverage is enabled
    pub alpha_to_coverage: bool,
    /// Formats for the color output attachments used by the pipeline
    pub color_formats: &'a [Format],
    /// Format for the depth attachment used by the pipeline
    ///
    /// If there is no depth attachment, [Format::Undefined] should be used
    pub depth_format: Format,
    /// Format for the stencil attachment used by the pipeline
    ///
    /// If there is no stencil attachment, [Format::Undefined] should be used
    pub stencil_format: Format,
    /// Optional embedded blend state
    ///
    /// If `blend_state` is `None`, blend state can be dynamically set using [CommandRHI::set_blend_state]
    pub blend_state: Option<BlendInfo>,
}

impl Default for RasterInfo<'_> {
    fn default() -> Self {
        Self {
            topology: Topology::TriangleList,
            cull: Cull::CCW,
            samples: SampleCount::X1,
            alpha_to_coverage: false,
            depth_format: Format::Undefined,
            stencil_format: Format::Undefined,
            color_formats: &[],
            blend_state: None,
        }
    }
}

/// Info for a compiled shader
///
/// Pass to [DeviceRHI::create_graphics_pipeline], [DeviceRHI::create_compute_pipeline], and
/// [DeviceRHI::create_meshlet_pipeline]. The same SPIR-V module compiled from Slang code
/// can have many entry points which can be referred to with the `entry` field.
///
/// ```
/// let spv = include_bytes!("triangle.spv"));
/// let text = rhi::read_spv(&mut std::io::Cursor::new(spv)).unwrap();
/// let vertex_ir = ShaderIR {
///     bytes: text,
///     entry: c"vertexMain",
/// };
/// ```
#[derive(PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ShaderIR<'a> {
    /// A slice of SPIR-V bytes.
    pub bytes: &'a [u32],
    /// The shader entry point
    ///
    /// Can be specified in slang with the following decoration:
    /// ```cpp
    /// [shader("vertex")]
    /// VertexOutput vertMain(/* snip */)
    /// ```
    /// And then simply use the name of the function as the entry.
    pub entry: &'a CStr,
}

/// Buffer memory type
///
/// See [DeviceRHI::create_buffer]
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Memory {
    /// Buffer memory will be writable from the host
    ///
    /// This is the suggested memory type for most buffer allocations. It allows fast sequential writes from the host and fast
    /// reads from the device.
    ///
    /// With this memory type, you should be careful not to perform reads or access memory in a non-sequential manner. As
    /// the memory may not be cached but is host coherent, even small reads from it can cause unnecessary bus traffic.
    ///
    /// On Vulkan, corresponds to `VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT`
    #[default]
    Upload,
    /// Buffer memory will be optimal for the device
    ///
    /// This is the suggested memory type for images that are not used for readback and buffers that will only be accessed
    /// by a device. Buffers created with this memory type may not be passed to [DeviceRHI::buffer_host_addr].
    ///
    /// On Vulkan, corresponds to `VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT`
    GpuOnly,
    /// Buffer memory will be cached on the host
    ///
    /// This is the suggested memory type for host readback. Unlike [Memory::Upload], this is not guaranteed to be
    /// coherent between the host and device, potentially necessitating a call to
    ///
    /// On Vulkan, corresponds to `VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_CACHED_BIT`
    Cached,
}

/// Which memory location to invalidate when calling [DeviceRHI::invalidate_memory_region]
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MemoryLocation {
    /// Invalidate host memory
    ///
    /// Use this when you want to read back memory from the host.
    Host,
    /// Invalidate device memory
    ///
    /// Use this when you write to a [Memory::Cached] buffer and want to read the memory from the device.
    Device,
}

/// Buffer memory usage
///
/// See [DeviceRHI::create_buffer]
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BufferUsage {
    /// Buffer memory is suitable for most usage
    ///
    /// These usages include:
    /// - Uniform buffers
    /// - Storage buffers
    /// - Staging buffers for upload
    /// - Readback buffers
    /// - Index buffers
    /// - Acceleration structures
    ///
    /// Among other things.
    #[default]
    General,
    /// Buffer memory is suitable for resource and sampler heaps
    ///
    /// Since GPUs typically require specialized methods of loading descriptors, this usage must be specified
    /// for any buffer that is passed to [CommandRHI::bind_descriptor_heap].
    DescriptorHeap,
}

/// Buffer creation info
///
/// Used with [DeviceRHI::create_buffer].
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BufferInfo {
    /// Type of memory requested
    pub memory: Memory,
    /// Requested memory size
    pub size: u64,
    /// Memory usage
    pub usage: BufferUsage,
}

/// Image usage
///
/// See [DeviceRHI::create_image]
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ImageUsage {
    /// Image is suitable for any usages suitable for its format
    #[default]
    General,
    /// Image is only used as a transient attachment within a render pass
    ///
    /// Such images cannot be used in transfer operations, cannot be sampled in shaders, and cannot be written to.
    TransientAttachment,
}

/// Image type
///
/// See [DeviceRHI::create_image]
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ImageType {
    /// Image is 1-dimensional
    Type1D = 0,
    /// Image is 2-dimensional
    Type2D = 1,
    /// Image is 3-dimensional
    Type3D = 2,
}

/// Image creation info
///
/// See [DeviceRHI::create_image].
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ImageInfo {
    /// Dimensionality of the image
    pub ty: ImageType,
    /// Dimensions of the image
    ///
    /// For 2D images, `dimensions[2]` is ignored and should be set to 1.
    ///
    /// For 1D images, `dimensions[1]` and `dimensions[2]` are ignored and should be set to 1.
    pub dimensions: UVec3,
    /// Number of mipmap levels the image has
    pub mip_count: u32,
    /// Number of layers the image has
    pub layer_count: u32,
    /// Number of samples the image has when used as a resolve attachment
    pub sample_count: SampleCount,
    /// Image format
    pub format: Format,
    /// Image usage
    pub usage: ImageUsage,
}
impl Default for ImageInfo {
    fn default() -> Self {
        Self {
            ty: ImageType::Type2D,
            dimensions: [0, 0, 0],
            mip_count: 1,
            layer_count: 1,
            sample_count: SampleCount::X1,
            format: Format::Undefined,
            usage: ImageUsage::General,
        }
    }
}

/// Texture filtering type for an immutable sampler
///
/// See [SamplerInfo].
#[repr(C)]
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub enum Filter {
    /// Nearest filtering
    ///
    /// A single value is chosen from the nearest texel
    Nearest = 0,
    /// Linear filtering
    ///
    /// Linear interpolate 8 (3D), 4 (2D), or 2 (1D) texel values
    Linear = 1,
}

/// Mipmap filtering type for an immutable sampler
///
/// See [SamplerInfo].
#[repr(C)]
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub enum MipmapMode {
    /// Nearest filtering
    ///
    /// A single value is chosen from the nearest texel
    Nearest = 0,
    /// Linear filtering
    ///
    /// Linear interpolate 8 (3D), 4 (2D), or 2 (1D) texel values
    Linear = 1,
}

/// Addressing mode for an immutable sampler
///
/// Determines what wrapping operations will be used when sampling outside the image bounds.
///
/// See [SamplerInfo].
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub enum SamplerAddressMode {
    /// Image will repeat
    ///
    /// `i = i mod size`
    #[default]
    Repeat = 0,
    /// Image will mirror and repeat
    ///
    /// `i = (size - 1) - mirror((i mod (2 * size)) - size)` where `mirror(n) = if n ≥ 0 then n else - (1 + n)`
    MirroredRepeat = 1,
    /// Image will clamp to the edge value
    ///
    /// `i = clamp(i, 0, size - 1)`
    ClampToEdge = 2,
    /// Image will clamp to the border value
    ///
    /// `i = clamp(i, -1, size)`
    ClampToBorder = 3,
    /// Image will mirror clamp to the edge
    ///
    /// `i = clamp(mirror(i), 0, size - 1)`
    MirrorClampToEdge = 4,
}

/// Immutable sampler creation info
///
/// There is no direct access to sampler objects, instead they are created alongside descriptors. When using
/// descriptor heaps, an immutable sampler descriptor can be created with [DeviceRHI::get_sampler_descriptor].
/// This can then be copied to a buffer created using [BufferUsage::DescriptorHeap] and then accessed with
/// an index from within a shader.
///
/// ```slang
/// let texture = Sampler2D.Handle(uint2(texture_id, sampler_id));
/// let color = texture.Sample(texture_uv);
/// ```
///
/// # Valid usage
/// - `anisotropy` should be between 0 and 16
/// - `lod_bias` should be less than 15
/// - `lod_range[0]` should be less than or equal to `lod_range[1]`
#[derive(Clone, Copy, PartialEq, PartialOrd)]
pub struct SamplerInfo {
    /// Magnification filter for lookups
    pub mag_filter: Filter,
    /// Minification filter for lookups
    pub min_filter: Filter,
    /// Mipmap filter for lookups
    pub mipmap_mode: MipmapMode,
    /// Addressing mode for out of bounds lookups
    ///
    /// Each value determines the behavior for one dimension.
    pub address_mode: [SamplerAddressMode; 3],
    /// Sampler anisotropy
    ///
    /// If `anisotropy > 1`, sampler anisotropy is enabled.
    pub anisotropy: f32,
    /// Mipmap LOD bias
    pub lod_bias: f32,
    /// Mipmap LOD range specified as `[min, max]`
    pub lod_range: [f32; 2],
    pub compare_op: Option<CompareOp>,
}
impl Default for SamplerInfo {
    fn default() -> Self {
        Self {
            mag_filter: Filter::Linear,
            min_filter: Filter::Linear,
            mipmap_mode: MipmapMode::Linear,
            address_mode: Default::default(),
            anisotropy: Default::default(),
            lod_bias: Default::default(),
            lod_range: Default::default(),
            compare_op: Default::default(),
        }
    }
}

/// Implementation defined data for an image descriptor
///
/// See [DeviceRHI::get_image_descriptor].
#[repr(C, align(32))]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ImageDescriptor {
    /// Raw data for an image descriptor
    ///
    /// You probably should not touch this, but it is valid to copy out and copy back in.
    pub inner: [u64; 4],
}

/// Implementation defined data for an immutable sampler descriptor
///
/// See [DeviceRHI::get_sampler_descriptor].
#[repr(C, align(32))]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SamplerDescriptor {
    /// Raw data for an immutable sampler descriptor
    ///
    /// You probably should not touch this, but it is valid to copy out and copy back in.
    pub inner: [u64; 4],
}

type UVec3 = [u32; 3];

/// Queue type
///
/// TODO: Multiple queue families are not unreasonable to support, but I need to conditionally make
/// everything `VK_SHARING_MODE_CONCURRENT` and slightly change device creation so you can query for multiple queues
/// and things are only made `VK_SHARING_MODE_CONCURRENT` when this is needed. I will almost certainly never expose
/// queue ownership transfers.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum QueueType {
    /// A queue that supports graphics, compute, and copy operations.
    Graphics, // Graphics, Compute, and Copy
              // Multiple queues require handling queue ownership, so there is no point
              // until I figure that out
              //Compute,  // Compute and Copy
              //Copy,     // Copy only
}

/// Device level functionality
///
pub trait DeviceRHI {
    /// Pipeline state object
    ///
    /// See [DeviceRHI::create_graphics_pipeline], [DeviceRHI::create_compute_pipeline], [DeviceRHI::create_meshlet_pipeline],
    /// and [crate::Pipeline].
    type Pipeline;

    /// Semaphore for device-host and device-device synchronization across multiple submissions
    ///
    /// See [DeviceRHI::create_semaphore] and [crate::Semaphore].
    type Semaphore;

    /// A submission queue
    ///
    /// See [DeviceRHI::create_queue] and [crate::Queue].
    type Queue: QueueRHI;

    /// A GPU resource handle
    ///
    /// See [crate::GpuPtr].
    type GpuPtr;

    /// Create a buffer
    ///
    /// Creates a buffer with the correct alignment and returns a handle. The handle can be freed with a
    /// call to [DeviceRHI::destroy_ptr]. For buffers visible from the host ([Memory::HostVisible] or
    /// [Memory::HostCoherent]), a host pointer can be acquired using [DeviceRHI::buffer_host_addr]. The device
    /// address can be acquired using [DeviceRHI::buffer_device_addr] which can be passed to the device with
    /// push data (see draw and dispatch commands in [CommandRHI]) or by writing the address to another buffer.
    ///
    /// All created buffers are owned by the device and are destroyed when the device is dropped. However, you should
    /// still manually free buffers that you no longer need.
    ///
    /// # Valid usage
    /// - `details.size` must be greater than 0
    /// - `details.size` must not be greater than the amount of available memory (maybe I should make this function fallible)
    fn create_buffer(&mut self, details: &BufferInfo) -> Self::GpuPtr;

    /// Create an image
    ///
    /// Creates an image with the specified details of sufficient size and returns a handle. The handle can be
    /// freed with a call to [DeviceRHI::destroy_image].
    ///
    /// Unlike buffers, images cannot be accessed directly and can only be
    /// accessed through a descriptor. A descriptor can be acquired by passing an image to [DeviceRHI::get_image_descriptor].
    /// The acquired descriptor data can be written to a buffer created with [BufferUsage::DescriptorHeap], see
    /// [CommandRHI::bind_descriptor_heap] for more details. Once written, the image can be accessed within a shader by
    /// creating an opaque handle using its index within the descriptor heap.
    ///
    /// ```slang
    /// let texture = Sampler2D.Handle(uint2(texture_id, sampler_id));
    /// let color = texture.Sample(texture_uv);
    /// ```
    ///
    /// All images created are owned by the device and are destroyed when the device is dropped. However, you should still
    /// manually free images that you no longer need.
    ///
    /// # Valid usage
    /// - TODO
    fn create_image(&mut self, details: &ImageInfo) -> GpuImage;

    /// Acquire a host mapped pointer to buffer
    ///
    /// The pointer can be used to copy data from the host for device use or to read data back from the device.
    ///
    /// # Valid usage
    /// - `ptr.size` and `ptr.offset` must be in bounds for the buffer
    /// - `ptr` must not be created with `Memory::DeviceLocal`
    /// - `ptr` must not be the null pointer
    ///
    /// # Safety
    /// This function is safe, however the following considerations need to be taken when using the host pointer:
    /// - Accesses must be within `[ptr..ptr.byte_add(size)]`
    /// - Pointer must not be accessed after [DeviceRHI::destroy_ptr] is called on the original allocation.
    /// - If memory type is `Memory::HostVisible`, the buffer may not have host memory backing and any read, even
    /// implicit, can have unexpected results. Only doing strict sequential writes is sufficient for correctness.
    /// - Accesses to the pointer must not race. A data race is defined as two simultaneous unsynchronized accesses
    /// where at least one is a write. Using a [Semaphore] where only one party has access to the memory region for
    /// a given value of the semaphore is sufficient. As is spatial partitioning.
    /// - Having a live [reference] is considered an implicit read.
    fn buffer_host_addr(&self, ptr: Self::GpuPtr) -> *mut u8;

    /// Acquire the device address of a buffer
    ///
    /// The pointer can be passed to the device using push data or by being written into another buffer. It can
    /// then be dereferenced from a shader to access the contained data.
    ///
    /// # Valid usage
    /// - `ptr.size` and `ptr.offset` must be in bounds for the buffer
    /// - `ptr` must not be the null pointer
    ///
    /// # Safety
    /// This function is safe, however the following considerations need to be taken when using the device pointer:
    /// - Accesses must be within `[*ptr..*(ptr+size)]`.
    /// - Pointer must not be accessed after [DeviceRHI::destroy_ptr] is called on the original allocation.
    /// - Accesses to the pointer must not race. A data race is defined as two simultaneous unsynchronized accesses
    /// where at least one is a write. Using a [Semaphore] where only one party has access to the memory region for
    /// a given value of the semaphore is sufficient. As is spatial partitioning.
    /// - Having a live [reference] is considered an implicit read.
    fn buffer_device_addr(&self, ptr: Self::GpuPtr) -> u64;

    /// Invalidate memory region for either host or device
    ///
    /// This should be called when attempting to read a buffer of type [Memory::Cached] on platforms without UMA.
    /// Note that performing a read without calling this function is not necessarily erronuous but can lead to seeing
    /// stale data.
    ///
    /// # Valid usage
    /// - `ptr` must be [Memory::Cached]
    /// - `ptr.size` and `ptr.offset` must be in bounds for the buffer.
    fn invalidate_memory_region(&self, ptr: Self::GpuPtr, location: MemoryLocation);

    /// Deallocate a buffer
    ///
    /// # Valid usage
    /// - `ptr` must have `offset` 0 and the same `size` that it had when created using [DeviceRHI::create_buffer]
    /// - `ptr` must be live
    /// - `ptr` must not be in use
    ///
    /// # Safety
    /// - `ptr` must not be in use when this function is called. Using a timeline semaphore to wait on all
    /// computations on the memory to complete is sufficient to ensure this.
    unsafe fn destroy_buffer(&mut self, ptr: Self::GpuPtr);

    /// Deallocate an image
    ///
    /// # Valid usage
    /// - `image` must have been created using [DeviceRHI::create_image]
    /// - `image` must not be a swapchain image
    /// - `image` must be live
    /// - `image` must not be in use
    ///
    /// # Safety
    /// - `image` must not be in use when this function is called. Using a timeline semaphore to wait on all
    /// computations on the image to complete is sufficient to ensure this.
    unsafe fn destroy_image(&mut self, image: GpuImage);

    /// Get bytes for a sampled image descriptor
    ///
    /// # Valid usage
    /// - `descriptor_heap` feature must be enabled
    /// - `image` must be live
    fn get_image_descriptor(&self, image: GpuImage) -> ImageDescriptor;

    /// Get bytes for a storage image descriptor
    ///
    /// # Valid usage
    /// - `descriptor_heap` feature must be enabled
    /// - `image` must be live
    fn get_image_descriptor_rw(&self, image: GpuImage) -> ImageDescriptor;

    /// Get bytes for an immutable sampler descriptor
    ///
    /// # Valid usage
    /// - `descriptor_heap` feature must be enabled
    /// - `desc` must be a valid [SamplerInfo] structure
    fn get_sampler_descriptor(&self, desc: &SamplerInfo) -> SamplerDescriptor;

    ///Write a sampled image descriptor to the managed descriptor heap
    ///
    /// # Valid usage
    /// - `idx` must be lower than the maximum number of descriptors
    /// - `image` must be a sampled image
    /// - `image` must be live
    fn write_sampled_image_descriptor(&mut self, idx: u32, image: GpuImage);

    /// Write a sampler descriptor to the managed descriptor heap
    ///
    /// # Valid usage
    /// - `idx` must be lower than the maximum number of descriptors
    /// - `sampler` must be a valid [SamplerInfo] structure
    fn write_sampler_descriptor(&mut self, idx: u32, sampler: &SamplerInfo);

    /// Write a storage image descriptor to the managed descriptor heap
    ///
    /// # Valid usage
    /// - `idx` must be lower than the maximum number of descriptors
    /// - `image` must be a storage image
    /// - `image` must be live
    fn write_storage_image_descriptor(&mut self, idx: u32, image: GpuImage);

    /// Acquire a submission queue and allocate command buffers
    ///
    /// Multiple queues are currently unsupported.
    ///
    /// # Valid usage
    /// - `command_pools` must be greater than 0.
    /// - `command_buffers_per_pool` must be greater than 0.
    fn create_queue(
        &mut self,
        ty: QueueType,
        command_pools: u32,
        command_buffers_per_pool: u32,
    ) -> Self::Queue;

    /// Create a timeline semaphore
    ///
    /// Timeline semaphores can be used for coarse synchronization between different submissions either to the
    /// same queue or to different queues as well as synchronizing with the host using [DeviceRHI::wait_semaphores].
    /// When created, a semaphore will have `initial_value` and then can be signalled within a command buffer using
    /// [CommandRHI::signal_after] and waited from a command buffer within a different submission using
    /// [CommandRHI::wait_before]. The order of calls within a command buffer and the particular command buffer of the
    /// submission are arbitrary.
    ///
    /// Note that semaphores cannot be used for fine grained synchronization within a single command buffer, for that
    /// purpose, use [CommandRHI::barrier] and [CommandRHI::image_barrier]. They also cannot be used to synchronize
    /// between multiple command buffers in a single submission.
    ///
    /// See [crate::Semaphore].
    fn create_semaphore(&mut self, initial_value: u64) -> Self::Semaphore;

    /// Wait using semaphores on the host
    ///
    /// This function will block on the host until each timeline semaphore has a value equal or greater to the
    /// respective value in the `values` array.
    ///
    /// # Valid usage
    /// - `semaphores` and `values` must have the same length
    fn wait_semaphores(&self, semaphores: &[Self::Semaphore], values: &[u64]);

    /// Create a compute pipeline
    ///
    /// # Safety
    /// - Parsing user input is inherently unsafe. `compute_ir.bytes` must be valid SPIR-V.
    ///
    /// # Valid usage
    /// - `compute_ir.entry_point` must be an entry point to a compute shader.
    unsafe fn create_compute_pipeline(&mut self, compute_ir: &ShaderIR) -> Self::Pipeline;

    /// Create a graphics pipeline
    ///
    /// # Safety
    /// - Parsing user input is inherently unsafe. `vertex_ir.bytes`, and `fragment_ir.bytes` must be valid SPIR-V.
    ///
    /// # Valid usage
    /// - `vertex_ir.entry_point` must be an entry point to a vertex shader.
    /// - `fragment_ir.entry_point` must be an entry point to a fragment shader.
    ///
    unsafe fn create_graphics_pipeline(
        &mut self,
        vertex_ir: &ShaderIR,
        fragment_ir: &ShaderIR,
        description: &RasterInfo,
    ) -> Self::Pipeline;

    /// Create a meshlet pipeline
    ///
    /// # Safety
    /// - Parsing user input is inherently unsafe. `task_ir.bytes`, `meshlet_ir.bytes`, and `fragment_ir.bytes` must be
    /// valid SPIR-V.
    ///
    /// # Valid usage
    /// - if `task_ir is not None, `task_ir.entry_point` must be an entry point to a task shader.
    /// - `meshlet_ir.entry_point` must be an entry point to a mesh shader.
    /// - `fragment_ir.entry_point` must be an entry point to a fragment shader.
    unsafe fn create_meshlet_pipeline(
        &mut self,
        task_ir: Option<&ShaderIR>,
        meshlet_ir: &ShaderIR,
        fragment_ir: &ShaderIR,
        description: &RasterInfo,
    ) -> Self::Pipeline;
}

/// Queue level functionality
///
/// Queues have their lifetimes associated with a device meaning that they are created with the device and are only
/// destroyed with a device, however they do own their command buffers.
///
/// # Example
/// ```
/// let mut command_buffers = vec![];
/// for i in 0..8 {
///     command_buffers.push(queue.begin_recording(command_pool as u32));
/// }
/// thread::scope(|s| {
///     for command_buffer in &mut command_buffers {
///         s.spawn(|| {
///             command_buffer.set_pipeline(&pipeline);
///             command_buffer.gpu_dispatch(&[], [64, 1, 1]);
///         });
///     }
/// });
/// queue.submit(&command_buffers).unwrap();
/// ```
///
/// See [DeviceRHI::create_queue]
pub trait QueueRHI {
    type CommandBuffer: CommandRHI;

    /// Start recording a command buffer
    ///
    /// # Valid usage
    /// - `command_pool` must be less than the `command_pools` argument passed to [DeviceRHI::create_queue]
    /// - This function must not be called more times
    fn begin_recording(&mut self, command_pool: u32) -> Self::CommandBuffer;

    /// Submit a sequence of command buffers to this queue
    ///
    /// After calling this function, the command pool associated with the given command buffers will be reset
    /// with the next call to [QueueRHI::begin_recording].
    ///
    /// # Valid usage
    /// - All command buffers must originate from this queue
    // TODO: it is likely fairly trivial to enforce this with lifetime arguments
    /// - All command buffers must originate from the same command pool
    /// - After submit is called, all command buffers from the same command pool acquired from begin_recording
    /// after the last submit are invalidated (including ones that are not submitted) and no further functions
    /// except [drop] should be called on them.
    ///
    /// # Safety
    /// - The submitted commands must not touch host memory in a way that would violate Rust's safety invariants.
    /// (I am not confident this can happen without additional unsafe code, but the basic gist is, be careful with
    /// buffer addresses you share between device and host.)
    /// - Any access(es) to resources during recording must be synchronized between the host and device. Under most
    /// cases this just means allocating a semaphore per command buffer. Making one call to [CommandRHI::signal_after]
    /// and then waiting on semaphores using [DeviceRHI::wait_semaphores].
    ///
    // TODO: Since we do not have fine grained synchronization with semaphores, it might be more sensible to move signals
    // and waits to submit like in Vulkan. Providing a simple flexible API that can do it all is likely difficult with
    // * `VkEvent`. I basically need to have a thread safe map of `VkEvent`s each matching a number passed to
    // [DeviceRHI::wait_before] and [DeviceRHI::signal_after]. `VkEvent` objects can be reused after successfully being
    // signalled but the value tracking is nontrivial and there is still the potential concern of too many `VkEvent`s being
    // created. I might visit this problem way later when I have a better general grasp into this API.
    ///
    /// # Errors
    /// Device loss may occur due to invalid command buffer usage
    unsafe fn submit(&mut self, command_buffers: &[Self::CommandBuffer]) -> Result<(), Error>;
}

bitflags::bitflags! {
    /// Pipeline stage flags
    ///
    /// Used for synchronization. See [CommandRHI::wait_before] and [CommandRHI::signal_after] for synchronization between
    /// queue submissions and with the host. See [CommandRHI::barrier] and [CommandRHI::image_barrier] for synchronization
    /// within a command buffer.
    ///
    /// Flags can be combined with `|` to refer to several stages at once.
    #[repr(transparent)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct Stage: u64 {
        /// No stage
        const NONE = 0x0;
        /// "Stage" before all pipeline stages
        ///
        /// If set to before, equivalent to [Stage::NONE]. If set to after, equivalent to [Stage::ALL_COMMANDS].
        const TOP_OF_PIPE = 0x1;
        /// Stage where indirect draw and indirect dispatch commands are issued
        ///
        /// This happens before [Stage::COMPUTE_SHADER], [Stage::VERTEX_SHADER], [Stage::TASK_SHADER], and
        /// [Stage::MESH_SHADER] depending on the pipeline.
        const DRAW_INDIRECT = 0x2;
        /// Vertex shader stage
        ///
        /// Happens before [Stage::FRAGMENT_SHADER]
        const VERTEX_SHADER = 0x8;
        /// Fragment or pixel shader stage
        ///
        /// Happens after [Stage::EARLY_FRAGMENT_TESTS] and [Stage::VERTEX_SHADER]. Happens before [Stage::LATE_FRAGMENT_TESTS]
        const FRAGMENT_SHADER = 0x80;
        /// The early fragment tests stage
        ///
        /// This stage includes depth and stencil tests before fragment shading and depth/stencil load operations.
        ///
        /// Happens before [Stage::FRAGMENT_SHADER].
        const EARLY_FRAGMENT_TESTS = 0x100;
        /// The late fragment tests stage
        ///
        /// This stage includes depth and stencil tests after fragment shading and depth/stencil store operations.
        ///
        /// Happens after [Stage::FRAGMENT_SHADER] and before [Stage::COLOR_ATTACHMENT_OUTPUT].
        const LATE_FRAGMENT_TESTS = 0x200;
        /// Final color output stage
        ///
        /// This stage includes load and store operations for color attachments, blending, and multisample resolve operations.
        ///
        /// Happens after [Stage::LATE_FRAGMENT_TESTS].
        const COLOR_ATTACHMENT_OUTPUT = 0x400;
        /// Compute shader stage
        const COMPUTE_SHADER = 0x800;
        /// Transfer operations stage
        ///
        /// This stage includes [Stage::COPY] and [Stage::BLIT], as well as resolve and clear commands.
        const TRANSFER = 0x1000;
        /// "Stage" after all pipeline stages
        ///
        /// If set to before, equivalent to [Stage::ALL_COMMANDS], if set to after, equivalent to [Stage::NONE].
        const BOTTOM_OF_PIPE = 0x2000;
        /// Host reads and writes of device memory
        ///
        /// Not a pipeline stage, but indicates to the device of potential hazards with host memory accesses.
        const HOST = 0x4000;
        /// All graphics commands
        ///
        /// [Stage::COLOR_ATTACHMENT_OUTPUT] is the "last" graphics command in a pipeline.
        const ALL_GRAPHICS = 0x8000;
        /// All commands that the queue supports
        const ALL_COMMANDS = 0x10000;
        /// Copy commands
        const COPY = 0x100000000;
        /// Blit commands
        // TODO: should probably split copy and blit again
        const BLIT = 0x400000000;
        /// Task shader stage
        ///
        /// If it exists, happens before [Stage::MESH_SHADER] and is unsequenced relative to other graphics pipeline
        /// stages.
        const TASK_SHADER = 0x00080000;
        /// Mesh shader stage
        ///
        /// Happens before [Stage::FRAGMENT_SHADER] and is unsequenced relative to other graphics pipeline stages.
        const MESH_SHADER = 0x00100000;
    }
}

/// Pipeline hazard
///
/// By default, calls to [CommandRHI::barrier] automatically make memory visible and available based on usage.
/// However, in certain scenarios, the correct access flags cannot be inferred just based on pipeline stages.
///
///
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Hazard {
    /// Hazards only based on stage flags
    ///
    /// This usually equates to flushing the GPU L2 cache but may have certain additional implications
    /// depending on the stage flags.
    None = 0x0,
    /// Indirect dispatch/draw buffer write-read hazard
    ///
    /// Indicates to the GPU that any indirect dispatches must wait until source writes to indirect buffers
    /// are made available. You will most likely use this with ([Stage::COMPUTE_SHADER], [Stage::COMPUTE_SHADER])
    /// or ([Stage::COMPUTE_SHADER], [Stage::DRAW_INDIRECT]).
    IndirectBuffer = 0x1,
    /// Descriptor heap write-read hazard
    ///
    /// Indicates that the source stage (usually [Stage::COMPUTE_SHADER]) writes to the descriptor heap.
    DescriptorHeap = 0x2,
    /// Flush all caches
    ///
    /// You should probably never use this, but it might be useful to check if the RHI has potential sync bugs.
    AllAccesses = 0x4,
}

pub type PushData<'a> = &'a [u8];

/// Structure for indirect drawing
///
/// You will most likely write to a buffer like this from within a shader.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct CommandDrawIndexedInstancedIndirect {
    pub index_count: u32,
    pub instance_count: u32,
    pub first_index: u32,
    pub vertex_offset: i32,
    pub first_instance: u32,
}

/// Structure for indirect dispatch
///
/// You will most likely write to a buffer like this from within a shader.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct CommandDispatchIndirect {
    pub x: u32,
    pub y: u32,
    pub z: u32,
}

/// Command buffer level functionality
///
/// Command buffers allow a series of device commands to be recorded between calls to [QueueRHI::begin_recording] and
/// [QueueRHI::submit]. Commands are queued in recording order but may complete out of order. In practice, this means
/// that you need to ensure any two commands that depend on each other need to explicitly synchronize. This can be
/// done using [CommandRHI::barrier] and [CommandRHI::image_barrier] within the same command buffer which require
/// that commands before the barrier need to reach at leas
///
/// # General rules
///
/// # Lifetime rules
/// The lifetime of a command buffer is associated with every other command buffer in the same command
/// pool. When a submission operation takes place, all command buffers within that pool (whether submitted
/// or not) are invalidated and any recorded commands that did not participate in the submission are ignored.
pub trait CommandRHI {
    type GpuPtr;
    type Pipeline;
    type Semaphore;

    /// Copy `src_buffer` to `dst_buffer`
    ///
    /// # Valid usage
    /// - `src_buffer` and `dst_buffer` must respectively be in bounds
    /// - `src_buffer.size` must be greater than or equal to `dst_buffer.size`
    fn copy_buffer(&mut self, src_buffer: Self::GpuPtr, dst_buffer: Self::GpuPtr);

    /// Copy `src_buffer` bytes to the `dst_image` region
    ///
    /// Texels are read tightly packed starting at `src_buffer.offset`.
    ///
    /// # Valid usage
    /// - `dst_image` must be within the bounds of its image
    /// - `src_buffer` must be large enough to hold the texels of the region
    fn copy_to_image(&mut self, src_buffer: Self::GpuPtr, dst_image: ImageCopyRegion);

    /// Copy the `src_image` region to `dst_buffer`
    ///
    /// Texels are written tightly packed starting at `dst_buffer.offset`.
    ///
    /// # Valid usage
    /// - `src_image` must be within the bounds of its image
    /// - `dst_buffer` must be large enough to hold the texels of the region
    fn copy_from_image(&mut self, src_image: ImageCopyRegion, dst_buffer: Self::GpuPtr);

    /// Copy the `src_image` region to the `dst_image` region
    ///
    /// If both regions have the same extent and the images have the same format, the texels are copied
    /// verbatim. Otherwise the source region is scaled to the destination region with linear filtering.
    ///
    /// # Valid usage
    /// - Both regions must be within the bounds of their images
    /// - Both regions must have the same number of layers
    /// - If the regions differ in extent or format, both formats must support blitting and linear filtering,
    /// and neither image may be multisampled
    /// - If the regions are of the same image, they must not overlap
    fn copy_image(&mut self, src_image: ImageCopyRegion, dst_image: ImageCopyRegion);

    /// Bind buffers to GPU visible descriptor heap
    ///
    /// If the arguments are not null, they will be bound to the respective descriptor heaps on the device.
    /// Subsequent compute and rendering commands are then able to use direct indices to the respective
    /// heap to fetch the respective resource.
    ///
    /// # Valid usage
    /// - `descriptor_heap` feature must be enabled.
    /// - if `resource_heap` is not null, it must be created with [BufferUsage::DescriptorHeap]
    /// - if `sampler_heap` is not null, it must be created with [BufferUsage::SamplerHeap]
    fn bind_descriptor_heap(&mut self, resource_heap: Self::GpuPtr, sampler_heap: Self::GpuPtr);

    /// Emit a pipeline barrier
    ///
    /// Stalls the pipeline such that all commands after this function call that belong to stage `after`
    /// wait until all commands before this function call that belong to stage `before`. This property
    /// is maintained with multiple submissions to the same queue.
    ///
    /// Example:
    /// ```
    /// command_buffer.draw(...);     // A
    /// command_buffer.dispatch(...); // B
    /// command_buffer.barrier(Stage::COMPUTE_SHADER, Stage::ALL_GRAPHICS);
    /// command_buffer.dispatch(...); // C
    /// command_buffer.draw(...);     // D
    /// // D is stalled until B is complete, A, B, and C can finish in any order
    /// ```
    fn barrier(&mut self, before: Stage, after: Stage, hazards: Hazard);

    /// Signal a semaphore after ALL commands of a stage of the current command buffer
    ///
    /// This can be used to synchronize with the host or with a different command buffer.
    ///
    /// Note that this operation cannot be used to synchronize between operations within the same command buffer.
    /// So, the position of this within a command buffer recording is not meaningful. However, this limitation
    /// might be lited in the future. For synchronizing operations within the current command buffer, use [CommandRHI::barrier].
    fn signal_after(&mut self, stage: Stage, semaphore: &Self::Semaphore, value: u64);

    /// Wait on a semaphore before ANY commands of a stage of the current command buffer.
    ///
    /// This can be used to synchronize with the host or with a different command buffer.
    ///
    /// Note that this operation cannot be used to synchronize between operations within the same command buffer.
    /// So the position of this within a command buffer recording is not meaningful. However, this limitation
    /// might be lited in the future. For synchronizing operations within the current command buffer, use [CommandRHI::barrier].
    fn wait_before(&mut self, stage: Stage, semaphore: &Self::Semaphore, value: u64);

    /// Set the active pipeline
    ///
    /// The active pipeline becomes the target of subsequent draw and dispatch commands.
    fn set_pipeline(&mut self, pipeline: &Self::Pipeline);

    /// Dynamically set depth-stencil state
    ///
    /// Pass `None` to disable depth and stencil tests, and `Some` to enable them with the provided parameters.
    ///
    /// # Valid Usage:
    /// - `self` must be in a render pass scope.
    fn set_depth_stencil_state(&mut self, state: Option<&DepthStencilInfo>);

    /// Dynamically set blend state
    ///
    /// # Valid usage
    /// - Device must be created with `dynamic_blend_state` enabled. See [crate::DeviceFeatures].
    /// - `self` must be in a render pass scope.
    fn set_blend_state(&mut self, state: Option<&BlendInfo>);

    /// Dynamically set scissor rectangle
    ///
    /// The scissor rectangle is set to the whole viewport by default, this can be called to
    /// restrict it.
    ///
    /// # Valid usage
    /// - The scissor rectangle must be in bounds of the viewport
    fn set_scissor(&mut self, offset: [u32; 2], extent: [u32; 2]);

    /// Dispatch compute work items
    ///
    /// # Valid usage
    /// - A compute pipeline must have bound using a previous call to [CommandRHI::set_pipeline].
    fn dispatch(&mut self, data: PushData, dimensions: UVec3);

    /// Dispatch compute work items using indirect parameters
    ///
    /// # Valid usage
    /// - A compute pipeline must have bound using a previous call to [CommandRHI::set_pipeline].
    fn dispatch_indirect(&mut self, data: PushData, indirect_buffer: Self::GpuPtr);

    /// Enter a render pass scope
    ///
    /// # Valid usage
    /// - `self` must NOT be in a render pass scope.
    fn begin_rendering(&mut self, desc: &RenderingInfo);

    /// Exit a render pass scope
    ///
    /// # Valid usage
    /// `self` must be in a render pass scope.
    fn end_rendering(&mut self);

    /// Draw primitives
    ///
    /// # Valid usage
    /// - `self` must be in a render pass scope.
    /// - A graphics pipeline must have been bound using a previous call to [CommandRHI::set_pipeline].
    /// - `data` must not exceed 256 bytes.
    fn draw(&mut self, data: PushData, indices: u32, instances: u32);

    /// Draw primitives using an index buffer
    ///
    /// # Valid usage
    /// - `self` must be in a render pass scope.
    /// - A graphics pipeline must have been bound using a previous call to [CommandRHI::set_pipeline].
    fn draw_indexed(&mut self, data: PushData, indices: Self::GpuPtr, instances: u32);

    /// Draw primitives using indirect parameters and an index buffer
    ///
    /// # Valid usage
    /// - `self` must be in a render pass scope.
    /// - A graphics pipeline must have been bound using a previous call to [CommandRHI::set_pipeline].
    fn draw_indexed_indirect(
        &mut self,
        data: PushData,
        indices: Self::GpuPtr,
        indirect: Self::GpuPtr,
    );

    /// Draw mesh task work items
    ///
    /// # Valid usage
    /// - `self` must be in a render pass scope.
    /// - A meshlet pipeline must have been bound using a previous call to [CommandRHI::set_pipeline].
    fn draw_meshlets(&mut self, data: PushData, dimension: UVec3);

    /// Draw mesh task work items using indirect parameters
    ///
    /// # Valid usage
    /// - `self` must be in a render pass scope.
    /// - A meshlet pipeline must have been bound using a previous call to [CommandRHI::set_pipeline].
    fn draw_meshlets_indirect(&mut self, data: PushData, dim_data: Self::GpuPtr);
}
