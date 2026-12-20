use ash::vk;

// This enum is so bloated that it gets its own file
/// Image format
///
/// Due to the complete nightmare of actually documenting this, please use the Vulkan docs:
/// [https://docs.vulkan.org/refpages/latest/refpages/source/VkFormat.html](https://docs.vulkan.org/refpages/latest/refpages/source/VkFormat.html)
#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, enum_iterator::Sequence)]
pub enum Format {
    Undefined = 0,
    R4G4_Unorm_Pack8 = 1,
    R4G4B4A4_Unorm_Pack16 = 2,
    B4G4R4A4_Unorm_Pack16 = 3,
    R5G6B5_Unorm_Pack16 = 4,
    B5G6R5_Unorm_Pack16 = 5,
    R5G5B5A1_Unorm_Pack16 = 6,
    B5G5R5A1_Unorm_Pack16 = 7,
    A1R5G5B5_Unorm_Pack16 = 8,
    R8_Unorm = 9,
    R8_Snorm = 10,
    R8_Uscaled = 11,
    R8_Sscaled = 12,
    R8_Uint = 13,
    R8_Sint = 14,
    R8_Srgb = 15,
    R8G8_Unorm = 16,
    R8G8_Snorm = 17,
    R8G8_Uscaled = 18,
    R8G8_Sscaled = 19,
    R8G8_Uint = 20,
    R8G8_Sint = 21,
    R8G8_Srgb = 22,
    R8G8B8_Unorm = 23,
    R8G8B8_Snorm = 24,
    R8G8B8_Uscaled = 25,
    R8G8B8_Sscaled = 26,
    R8G8B8_Uint = 27,
    R8G8B8_Sint = 28,
    R8G8B8_Srgb = 29,
    B8G8R8_Unorm = 30,
    B8G8R8_Snorm = 31,
    B8G8R8_Uscaled = 32,
    B8G8R8_Sscaled = 33,
    B8G8R8_Uint = 34,
    B8G8R8_Sint = 35,
    B8G8R8_Srgb = 36,
    R8G8B8A8_Unorm = 37,
    R8G8B8A8_Snorm = 38,
    R8G8B8A8_Uscaled = 39,
    R8G8B8A8_Sscaled = 40,
    R8G8B8A8_Uint = 41,
    R8G8B8A8_Sint = 42,
    R8G8B8A8_Srgb = 43,
    B8G8R8A8_Unorm = 44,
    B8G8R8A8_Snorm = 45,
    B8G8R8A8_Uscaled = 46,
    B8G8R8A8_Sscaled = 47,
    B8G8R8A8_Uint = 48,
    B8G8R8A8_Sint = 49,
    B8G8R8A8_Srgb = 50,
    A8B8G8R8_Unorm_Pack32 = 51,
    A8B8G8R8_Snorm_Pack32 = 52,
    A8B8G8R8_Uscaled_Pack32 = 53,
    A8B8G8R8_Sscaled_Pack32 = 54,
    A8B8G8R8_Uint_Pack32 = 55,
    A8B8G8R8_Sint_Pack32 = 56,
    A8B8G8R8_Srgb_Pack32 = 57,
    A2R10G10B10_Unorm_Pack32 = 58,
    A2R10G10B10_Snorm_Pack32 = 59,
    A2R10G10B10_Uscaled_Pack32 = 60,
    A2R10G10B10_Sscaled_Pack32 = 61,
    A2R10G10B10_Uint_Pack32 = 62,
    A2R10G10B10_Sint_Pack32 = 63,
    A2B10G10R10_Unorm_Pack32 = 64,
    A2B10G10R10_Snorm_Pack32 = 65,
    A2B10G10R10_Uscaled_Pack32 = 66,
    A2B10G10R10_Sscaled_Pack32 = 67,
    A2B10G10R10_Uint_Pack32 = 68,
    A2B10G10R10_Sint_Pack32 = 69,
    R16_Unorm = 70,
    R16_Snorm = 71,
    R16_Uscaled = 72,
    R16_Sscaled = 73,
    R16_Uint = 74,
    R16_Sint = 75,
    R16_Sfloat = 76,
    R16G16_Unorm = 77,
    R16G16_Snorm = 78,
    R16G16_Uscaled = 79,
    R16G16_Sscaled = 80,
    R16G16_Uint = 81,
    R16G16_Sint = 82,
    R16G16_Sfloat = 83,
    R16G16B16_Unorm = 84,
    R16G16B16_Snorm = 85,
    R16G16B16_Uscaled = 86,
    R16G16B16_Sscaled = 87,
    R16G16B16_Uint = 88,
    R16G16B16_Sint = 89,
    R16G16B16_Sfloat = 90,
    R16G16B16A16_Unorm = 91,
    R16G16B16A16_Snorm = 92,
    R16G16B16A16_Uscaled = 93,
    R16G16B16A16_Sscaled = 94,
    R16G16B16A16_Uint = 95,
    R16G16B16A16_Sint = 96,
    R16G16B16A16_Sfloat = 97,
    R32_Uint = 98,
    R32_Sint = 99,
    R32_Sfloat = 100,
    R32G32_Uint = 101,
    R32G32_Sint = 102,
    R32G32_Sfloat = 103,
    R32G32B32_Uint = 104,
    R32G32B32_Sint = 105,
    R32G32B32_Sfloat = 106,
    R32G32B32A32_Uint = 107,
    R32G32B32A32_Sint = 108,
    R32G32B32A32_Sfloat = 109,
    R64_Uint = 110,
    R64_Sint = 111,
    R64_Sfloat = 112,
    R64G64_Uint = 113,
    R64G64_Sint = 114,
    R64G64_Sfloat = 115,
    R64G64B64_Uint = 116,
    R64G64B64_Sint = 117,
    R64G64B64_Sfloat = 118,
    R64G64B64A64_Uint = 119,
    R64G64B64A64_Sint = 120,
    R64G64B64A64_Sfloat = 121,
    B10G11R11_Ufloat_Pack32 = 122,
    E5B9G9R9_Ufloat_Pack32 = 123,
    D16_Unorm = 124,
    X8_D24_Unorm_Pack32 = 125,
    D32_Sfloat = 126,
    S8_Uint = 127,
    D16_Unorm_S8_Uint = 128,
    D24_Unorm_S8_Uint = 129,
    D32_Sfloat_S8_Uint = 130,
    BC1_RGB_Unorm_Block = 131,
    BC1_RGB_Srgb_Block = 132,
    BC1_RGBA_Unorm_Block = 133,
    BC1_RGBA_Srgb_Block = 134,
    BC2_Unorm_Block = 135,
    BC2_Srgb_Block = 136,
    BC3_Unorm_Block = 137,
    BC3_Srgb_Block = 138,
    BC4_Unorm_Block = 139,
    BC4_Snorm_Block = 140,
    BC5_Unorm_Block = 141,
    BC5_Snorm_Block = 142,
    BC6H_Ufloat_Block = 143,
    BC6H_Sfloat_Block = 144,
    BC7_Unorm_Block = 145,
    BC7_Srgb_Block = 146,
    ETC2_R8G8B8_Unorm_Block = 147,
    ETC2_R8G8B8_Srgb_Block = 148,
    ETC2_R8G8B8A1_Unorm_Block = 149,
    ETC2_R8G8B8A1_Srgb_Block = 150,
    ETC2_R8G8B8A8_Unorm_Block = 151,
    ETC2_R8G8B8A8_Srgb_Block = 152,
    EAC_R11_Unorm_Block = 153,
    EAC_R11_Snorm_Block = 154,
    EAC_R11G11_Unorm_Block = 155,
    EAC_R11G11_Snorm_Block = 156,
    ASTC_4X4_Unorm_Block = 157,
    ASTC_4X4_Srgb_Block = 158,
    ASTC_5X4_Unorm_Block = 159,
    ASTC_5X4_Srgb_Block = 160,
    ASTC_5X5_Unorm_Block = 161,
    ASTC_5X5_Srgb_Block = 162,
    ASTC_6X5_Unorm_Block = 163,
    ASTC_6X5_Srgb_Block = 164,
    ASTC_6X6_Unorm_Block = 165,
    ASTC_6X6_Srgb_Block = 166,
    ASTC_8X5_Unorm_Block = 167,
    ASTC_8X5_Srgb_Block = 168,
    ASTC_8X6_Unorm_Block = 169,
    ASTC_8X6_Srgb_Block = 170,
    ASTC_8X8_Unorm_Block = 171,
    ASTC_8X8_Srgb_Block = 172,
    ASTC_10X5_Unorm_Block = 173,
    ASTC_10X5_Srgb_Block = 174,
    ASTC_10X6_Unorm_Block = 175,
    ASTC_10X6_Srgb_Block = 176,
    ASTC_10X8_Unorm_Block = 177,
    ASTC_10X8_Srgb_Block = 178,
    ASTC_10X10_Unorm_Block = 179,
    ASTC_10X10_Srgb_Block = 180,
    ASTC_12X10_Unorm_Block = 181,
    ASTC_12X10_Srgb_Block = 182,
    ASTC_12X12_Unorm_Block = 183,
    ASTC_12X12_Srgb_Block = 184,
    ASTC_4X4_Sfloat_Block = 1000066000,
    ASTC_5X4_Sfloat_Block = 1000066001,
    ASTC_5X5_Sfloat_Block = 1000066002,
    ASTC_6X5_Sfloat_Block = 1000066003,
    ASTC_6X6_Sfloat_Block = 1000066004,
    ASTC_8X5_Sfloat_Block = 1000066005,
    ASTC_8X6_Sfloat_Block = 1000066006,
    ASTC_8X8_Sfloat_Block = 1000066007,
    ASTC_10X5_Sfloat_Block = 1000066008,
    ASTC_10X6_Sfloat_Block = 1000066009,
    ASTC_10X8_Sfloat_Block = 1000066010,
    ASTC_10X10_Sfloat_Block = 1000066011,
    ASTC_12X10_Sfloat_Block = 1000066012,
    ASTC_12X12_Sfloat_Block = 1000066013,
    G8B8G8R8_422_Unorm = 1000156000,
    B8G8R8G8_422_Unorm = 1000156001,
    G8_B8_R8_3PLANE_420_Unorm = 1000156002,
    G8_B8R8_2PLANE_420_Unorm = 1000156003,
    G8_B8_R8_3PLANE_422_Unorm = 1000156004,
    G8_B8R8_2PLANE_422_Unorm = 1000156005,
    G8_B8_R8_3PLANE_444_Unorm = 1000156006,
    R10X6_Unorm_Pack16 = 1000156007,
    R10X6G10X6_Unorm_2PACK16 = 1000156008,
    R10X6G10X6B10X6A10X6_Unorm_4PACK16 = 1000156009,
    G10X6B10X6G10X6R10X6_422_Unorm_4PACK16 = 1000156010,
    B10X6G10X6R10X6G10X6_422_Unorm_4PACK16 = 1000156011,
    G10X6_B10X6_R10X6_3PLANE_420_Unorm_3PACK16 = 1000156012,
    G10X6_B10X6R10X6_2PLANE_420_Unorm_3PACK16 = 1000156013,
    G10X6_B10X6_R10X6_3PLANE_422_Unorm_3PACK16 = 1000156014,
    G10X6_B10X6R10X6_2PLANE_422_Unorm_3PACK16 = 1000156015,
    G10X6_B10X6_R10X6_3PLANE_444_Unorm_3PACK16 = 1000156016,
    R12X4_Unorm_Pack16 = 1000156017,
    R12X4G12X4_Unorm_2PACK16 = 1000156018,
    R12X4G12X4B12X4A12X4_Unorm_4PACK16 = 1000156019,
    G12X4B12X4G12X4R12X4_422_Unorm_4PACK16 = 1000156020,
    B12X4G12X4R12X4G12X4_422_Unorm_4PACK16 = 1000156021,
    G12X4_B12X4_R12X4_3PLANE_420_Unorm_3PACK16 = 1000156022,
    G12X4_B12X4R12X4_2PLANE_420_Unorm_3PACK16 = 1000156023,
    G12X4_B12X4_R12X4_3PLANE_422_Unorm_3PACK16 = 1000156024,
    G12X4_B12X4R12X4_2PLANE_422_Unorm_3PACK16 = 1000156025,
    G12X4_B12X4_R12X4_3PLANE_444_Unorm_3PACK16 = 1000156026,
    G16B16G16R16_422_Unorm = 1000156027,
    B16G16R16G16_422_Unorm = 1000156028,
    G16_B16_R16_3PLANE_420_Unorm = 1000156029,
    G16_B16R16_2PLANE_420_Unorm = 1000156030,
    G16_B16_R16_3PLANE_422_Unorm = 1000156031,
    G16_B16R16_2PLANE_422_Unorm = 1000156032,
    G16_B16_R16_3PLANE_444_Unorm = 1000156033,
    G8_B8R8_2PLANE_444_Unorm = 1000330000,
    G10X6_B10X6R10X6_2PLANE_444_Unorm_3PACK16 = 1000330001,
    G12X4_B12X4R12X4_2PLANE_444_Unorm_3PACK16 = 1000330002,
    G16_B16R16_2PLANE_444_Unorm = 1000330003,
    A4R4G4B4_Unorm_Pack16 = 1000340000,
    A4B4G4R4_Unorm_Pack16 = 1000340001,
    A1B5G5R5_Unorm_Pack16 = 1000470000,
    A8_Unorm = 1000470001,
}

impl From<Format> for vk::Format {
    fn from(value: Format) -> Self {
        match value {
            Format::Undefined => vk::Format::UNDEFINED,
            Format::R4G4_Unorm_Pack8 => vk::Format::R4G4_UNORM_PACK8,
            Format::R4G4B4A4_Unorm_Pack16 => vk::Format::R4G4B4A4_UNORM_PACK16,
            Format::B4G4R4A4_Unorm_Pack16 => vk::Format::B4G4R4A4_UNORM_PACK16,
            Format::R5G6B5_Unorm_Pack16 => vk::Format::R5G6B5_UNORM_PACK16,
            Format::B5G6R5_Unorm_Pack16 => vk::Format::B5G6R5_UNORM_PACK16,
            Format::R5G5B5A1_Unorm_Pack16 => vk::Format::R5G5B5A1_UNORM_PACK16,
            Format::B5G5R5A1_Unorm_Pack16 => vk::Format::B5G5R5A1_UNORM_PACK16,
            Format::A1R5G5B5_Unorm_Pack16 => vk::Format::A1R5G5B5_UNORM_PACK16,
            Format::R8_Unorm => vk::Format::R8_UNORM,
            Format::R8_Snorm => vk::Format::R8_SNORM,
            Format::R8_Uscaled => vk::Format::R8_USCALED,
            Format::R8_Sscaled => vk::Format::R8_SSCALED,
            Format::R8_Uint => vk::Format::R8_UINT,
            Format::R8_Sint => vk::Format::R8_SINT,
            Format::R8_Srgb => vk::Format::R8_SRGB,
            Format::R8G8_Unorm => vk::Format::R8G8_UNORM,
            Format::R8G8_Snorm => vk::Format::R8G8_SNORM,
            Format::R8G8_Uscaled => vk::Format::R8G8_USCALED,
            Format::R8G8_Sscaled => vk::Format::R8G8_SSCALED,
            Format::R8G8_Uint => vk::Format::R8G8_UINT,
            Format::R8G8_Sint => vk::Format::R8G8_SINT,
            Format::R8G8_Srgb => vk::Format::R8G8_SRGB,
            Format::R8G8B8_Unorm => vk::Format::R8G8B8_UNORM,
            Format::R8G8B8_Snorm => vk::Format::R8G8B8_SNORM,
            Format::R8G8B8_Uscaled => vk::Format::R8G8B8_USCALED,
            Format::R8G8B8_Sscaled => vk::Format::R8G8B8_SSCALED,
            Format::R8G8B8_Uint => vk::Format::R8G8B8_UINT,
            Format::R8G8B8_Sint => vk::Format::R8G8B8_SINT,
            Format::R8G8B8_Srgb => vk::Format::R8G8B8_SRGB,
            Format::B8G8R8_Unorm => vk::Format::B8G8R8_UNORM,
            Format::B8G8R8_Snorm => vk::Format::B8G8R8_SNORM,
            Format::B8G8R8_Uscaled => vk::Format::B8G8R8_USCALED,
            Format::B8G8R8_Sscaled => vk::Format::B8G8R8_SSCALED,
            Format::B8G8R8_Uint => vk::Format::B8G8R8_UINT,
            Format::B8G8R8_Sint => vk::Format::B8G8R8_SINT,
            Format::B8G8R8_Srgb => vk::Format::B8G8R8_SRGB,
            Format::R8G8B8A8_Unorm => vk::Format::R8G8B8A8_UNORM,
            Format::R8G8B8A8_Snorm => vk::Format::R8G8B8A8_SNORM,
            Format::R8G8B8A8_Uscaled => vk::Format::R8G8B8A8_USCALED,
            Format::R8G8B8A8_Sscaled => vk::Format::R8G8B8A8_SSCALED,
            Format::R8G8B8A8_Uint => vk::Format::R8G8B8A8_UINT,
            Format::R8G8B8A8_Sint => vk::Format::R8G8B8A8_SINT,
            Format::R8G8B8A8_Srgb => vk::Format::R8G8B8A8_SRGB,
            Format::B8G8R8A8_Unorm => vk::Format::B8G8R8A8_UNORM,
            Format::B8G8R8A8_Snorm => vk::Format::B8G8R8A8_SNORM,
            Format::B8G8R8A8_Uscaled => vk::Format::B8G8R8A8_USCALED,
            Format::B8G8R8A8_Sscaled => vk::Format::B8G8R8A8_SSCALED,
            Format::B8G8R8A8_Uint => vk::Format::B8G8R8A8_UINT,
            Format::B8G8R8A8_Sint => vk::Format::B8G8R8A8_SINT,
            Format::B8G8R8A8_Srgb => vk::Format::B8G8R8A8_SRGB,
            Format::A8B8G8R8_Unorm_Pack32 => vk::Format::A8B8G8R8_UNORM_PACK32,
            Format::A8B8G8R8_Snorm_Pack32 => vk::Format::A8B8G8R8_SNORM_PACK32,
            Format::A8B8G8R8_Uscaled_Pack32 => vk::Format::A8B8G8R8_USCALED_PACK32,
            Format::A8B8G8R8_Sscaled_Pack32 => vk::Format::A8B8G8R8_SSCALED_PACK32,
            Format::A8B8G8R8_Uint_Pack32 => vk::Format::A8B8G8R8_UINT_PACK32,
            Format::A8B8G8R8_Sint_Pack32 => vk::Format::A8B8G8R8_SINT_PACK32,
            Format::A8B8G8R8_Srgb_Pack32 => vk::Format::A8B8G8R8_SRGB_PACK32,
            Format::A2R10G10B10_Unorm_Pack32 => vk::Format::A2R10G10B10_UNORM_PACK32,
            Format::A2R10G10B10_Snorm_Pack32 => vk::Format::A2R10G10B10_SNORM_PACK32,
            Format::A2R10G10B10_Uscaled_Pack32 => vk::Format::A2R10G10B10_USCALED_PACK32,
            Format::A2R10G10B10_Sscaled_Pack32 => vk::Format::A2R10G10B10_SSCALED_PACK32,
            Format::A2R10G10B10_Uint_Pack32 => vk::Format::A2R10G10B10_UINT_PACK32,
            Format::A2R10G10B10_Sint_Pack32 => vk::Format::A2R10G10B10_SINT_PACK32,
            Format::A2B10G10R10_Unorm_Pack32 => vk::Format::A2B10G10R10_UNORM_PACK32,
            Format::A2B10G10R10_Snorm_Pack32 => vk::Format::A2B10G10R10_SNORM_PACK32,
            Format::A2B10G10R10_Uscaled_Pack32 => vk::Format::A2B10G10R10_USCALED_PACK32,
            Format::A2B10G10R10_Sscaled_Pack32 => vk::Format::A2B10G10R10_SSCALED_PACK32,
            Format::A2B10G10R10_Uint_Pack32 => vk::Format::A2B10G10R10_UINT_PACK32,
            Format::A2B10G10R10_Sint_Pack32 => vk::Format::A2B10G10R10_SINT_PACK32,
            Format::R16_Unorm => vk::Format::R16_UNORM,
            Format::R16_Snorm => vk::Format::R16_SNORM,
            Format::R16_Uscaled => vk::Format::R16_USCALED,
            Format::R16_Sscaled => vk::Format::R16_SSCALED,
            Format::R16_Uint => vk::Format::R16_UINT,
            Format::R16_Sint => vk::Format::R16_SINT,
            Format::R16_Sfloat => vk::Format::R16_SFLOAT,
            Format::R16G16_Unorm => vk::Format::R16G16_UNORM,
            Format::R16G16_Snorm => vk::Format::R16G16_SNORM,
            Format::R16G16_Uscaled => vk::Format::R16G16_USCALED,
            Format::R16G16_Sscaled => vk::Format::R16G16_SSCALED,
            Format::R16G16_Uint => vk::Format::R16G16_UINT,
            Format::R16G16_Sint => vk::Format::R16G16_SINT,
            Format::R16G16_Sfloat => vk::Format::R16G16_SFLOAT,
            Format::R16G16B16_Unorm => vk::Format::R16G16B16_UNORM,
            Format::R16G16B16_Snorm => vk::Format::R16G16B16_SNORM,
            Format::R16G16B16_Uscaled => vk::Format::R16G16B16_USCALED,
            Format::R16G16B16_Sscaled => vk::Format::R16G16B16_SSCALED,
            Format::R16G16B16_Uint => vk::Format::R16G16B16_UINT,
            Format::R16G16B16_Sint => vk::Format::R16G16B16_SINT,
            Format::R16G16B16_Sfloat => vk::Format::R16G16B16_SFLOAT,
            Format::R16G16B16A16_Unorm => vk::Format::R16G16B16A16_UNORM,
            Format::R16G16B16A16_Snorm => vk::Format::R16G16B16A16_SNORM,
            Format::R16G16B16A16_Uscaled => vk::Format::R16G16B16A16_USCALED,
            Format::R16G16B16A16_Sscaled => vk::Format::R16G16B16A16_SSCALED,
            Format::R16G16B16A16_Uint => vk::Format::R16G16B16A16_UINT,
            Format::R16G16B16A16_Sint => vk::Format::R16G16B16A16_SINT,
            Format::R16G16B16A16_Sfloat => vk::Format::R16G16B16A16_SFLOAT,
            Format::R32_Uint => vk::Format::R32_UINT,
            Format::R32_Sint => vk::Format::R32_SINT,
            Format::R32_Sfloat => vk::Format::R32_SFLOAT,
            Format::R32G32_Uint => vk::Format::R32G32_UINT,
            Format::R32G32_Sint => vk::Format::R32G32_SINT,
            Format::R32G32_Sfloat => vk::Format::R32G32_SFLOAT,
            Format::R32G32B32_Uint => vk::Format::R32G32B32_UINT,
            Format::R32G32B32_Sint => vk::Format::R32G32B32_SINT,
            Format::R32G32B32_Sfloat => vk::Format::R32G32B32_SFLOAT,
            Format::R32G32B32A32_Uint => vk::Format::R32G32B32A32_UINT,
            Format::R32G32B32A32_Sint => vk::Format::R32G32B32A32_SINT,
            Format::R32G32B32A32_Sfloat => vk::Format::R32G32B32A32_SFLOAT,
            Format::R64_Uint => vk::Format::R64_UINT,
            Format::R64_Sint => vk::Format::R64_SINT,
            Format::R64_Sfloat => vk::Format::R64_SFLOAT,
            Format::R64G64_Uint => vk::Format::R64G64_UINT,
            Format::R64G64_Sint => vk::Format::R64G64_SINT,
            Format::R64G64_Sfloat => vk::Format::R64G64_SFLOAT,
            Format::R64G64B64_Uint => vk::Format::R64G64B64_UINT,
            Format::R64G64B64_Sint => vk::Format::R64G64B64_SINT,
            Format::R64G64B64_Sfloat => vk::Format::R64G64B64_SFLOAT,
            Format::R64G64B64A64_Uint => vk::Format::R64G64B64A64_UINT,
            Format::R64G64B64A64_Sint => vk::Format::R64G64B64A64_SINT,
            Format::R64G64B64A64_Sfloat => vk::Format::R64G64B64A64_SFLOAT,
            Format::B10G11R11_Ufloat_Pack32 => vk::Format::B10G11R11_UFLOAT_PACK32,
            Format::E5B9G9R9_Ufloat_Pack32 => vk::Format::E5B9G9R9_UFLOAT_PACK32,
            Format::D16_Unorm => vk::Format::D16_UNORM,
            Format::X8_D24_Unorm_Pack32 => vk::Format::X8_D24_UNORM_PACK32,
            Format::D32_Sfloat => vk::Format::D32_SFLOAT,
            Format::S8_Uint => vk::Format::S8_UINT,
            Format::D16_Unorm_S8_Uint => vk::Format::D16_UNORM_S8_UINT,
            Format::D24_Unorm_S8_Uint => vk::Format::D24_UNORM_S8_UINT,
            Format::D32_Sfloat_S8_Uint => vk::Format::D32_SFLOAT_S8_UINT,
            Format::BC1_RGB_Unorm_Block => vk::Format::BC1_RGB_UNORM_BLOCK,
            Format::BC1_RGB_Srgb_Block => vk::Format::BC1_RGB_SRGB_BLOCK,
            Format::BC1_RGBA_Unorm_Block => vk::Format::BC1_RGBA_UNORM_BLOCK,
            Format::BC1_RGBA_Srgb_Block => vk::Format::BC1_RGBA_SRGB_BLOCK,
            Format::BC2_Unorm_Block => vk::Format::BC2_UNORM_BLOCK,
            Format::BC2_Srgb_Block => vk::Format::BC2_SRGB_BLOCK,
            Format::BC3_Unorm_Block => vk::Format::BC3_UNORM_BLOCK,
            Format::BC3_Srgb_Block => vk::Format::BC3_SRGB_BLOCK,
            Format::BC4_Unorm_Block => vk::Format::BC4_UNORM_BLOCK,
            Format::BC4_Snorm_Block => vk::Format::BC4_SNORM_BLOCK,
            Format::BC5_Unorm_Block => vk::Format::BC5_UNORM_BLOCK,
            Format::BC5_Snorm_Block => vk::Format::BC5_SNORM_BLOCK,
            Format::BC6H_Ufloat_Block => vk::Format::BC6H_UFLOAT_BLOCK,
            Format::BC6H_Sfloat_Block => vk::Format::BC6H_SFLOAT_BLOCK,
            Format::BC7_Unorm_Block => vk::Format::BC7_UNORM_BLOCK,
            Format::BC7_Srgb_Block => vk::Format::BC7_SRGB_BLOCK,
            Format::ETC2_R8G8B8_Unorm_Block => vk::Format::ETC2_R8G8B8_UNORM_BLOCK,
            Format::ETC2_R8G8B8_Srgb_Block => vk::Format::ETC2_R8G8B8_SRGB_BLOCK,
            Format::ETC2_R8G8B8A1_Unorm_Block => vk::Format::ETC2_R8G8B8A1_UNORM_BLOCK,
            Format::ETC2_R8G8B8A1_Srgb_Block => vk::Format::ETC2_R8G8B8A1_SRGB_BLOCK,
            Format::ETC2_R8G8B8A8_Unorm_Block => vk::Format::ETC2_R8G8B8A8_UNORM_BLOCK,
            Format::ETC2_R8G8B8A8_Srgb_Block => vk::Format::ETC2_R8G8B8A8_SRGB_BLOCK,
            Format::EAC_R11_Unorm_Block => vk::Format::EAC_R11_UNORM_BLOCK,
            Format::EAC_R11_Snorm_Block => vk::Format::EAC_R11_SNORM_BLOCK,
            Format::EAC_R11G11_Unorm_Block => vk::Format::EAC_R11G11_UNORM_BLOCK,
            Format::EAC_R11G11_Snorm_Block => vk::Format::EAC_R11G11_SNORM_BLOCK,
            Format::ASTC_4X4_Unorm_Block => vk::Format::ASTC_4X4_UNORM_BLOCK,
            Format::ASTC_4X4_Srgb_Block => vk::Format::ASTC_4X4_SRGB_BLOCK,
            Format::ASTC_5X4_Unorm_Block => vk::Format::ASTC_5X4_UNORM_BLOCK,
            Format::ASTC_5X4_Srgb_Block => vk::Format::ASTC_5X4_SRGB_BLOCK,
            Format::ASTC_5X5_Unorm_Block => vk::Format::ASTC_5X5_UNORM_BLOCK,
            Format::ASTC_5X5_Srgb_Block => vk::Format::ASTC_5X5_SRGB_BLOCK,
            Format::ASTC_6X5_Unorm_Block => vk::Format::ASTC_6X5_UNORM_BLOCK,
            Format::ASTC_6X5_Srgb_Block => vk::Format::ASTC_6X5_SRGB_BLOCK,
            Format::ASTC_6X6_Unorm_Block => vk::Format::ASTC_6X6_UNORM_BLOCK,
            Format::ASTC_6X6_Srgb_Block => vk::Format::ASTC_6X6_SRGB_BLOCK,
            Format::ASTC_8X5_Unorm_Block => vk::Format::ASTC_8X5_UNORM_BLOCK,
            Format::ASTC_8X5_Srgb_Block => vk::Format::ASTC_8X5_SRGB_BLOCK,
            Format::ASTC_8X6_Unorm_Block => vk::Format::ASTC_8X6_UNORM_BLOCK,
            Format::ASTC_8X6_Srgb_Block => vk::Format::ASTC_8X6_SRGB_BLOCK,
            Format::ASTC_8X8_Unorm_Block => vk::Format::ASTC_8X8_UNORM_BLOCK,
            Format::ASTC_8X8_Srgb_Block => vk::Format::ASTC_8X8_SRGB_BLOCK,
            Format::ASTC_10X5_Unorm_Block => vk::Format::ASTC_10X5_UNORM_BLOCK,
            Format::ASTC_10X5_Srgb_Block => vk::Format::ASTC_10X5_SRGB_BLOCK,
            Format::ASTC_10X6_Unorm_Block => vk::Format::ASTC_10X6_UNORM_BLOCK,
            Format::ASTC_10X6_Srgb_Block => vk::Format::ASTC_10X6_SRGB_BLOCK,
            Format::ASTC_10X8_Unorm_Block => vk::Format::ASTC_10X8_UNORM_BLOCK,
            Format::ASTC_10X8_Srgb_Block => vk::Format::ASTC_10X8_SRGB_BLOCK,
            Format::ASTC_10X10_Unorm_Block => vk::Format::ASTC_10X10_UNORM_BLOCK,
            Format::ASTC_10X10_Srgb_Block => vk::Format::ASTC_10X10_SRGB_BLOCK,
            Format::ASTC_12X10_Unorm_Block => vk::Format::ASTC_12X10_UNORM_BLOCK,
            Format::ASTC_12X10_Srgb_Block => vk::Format::ASTC_12X10_SRGB_BLOCK,
            Format::ASTC_12X12_Unorm_Block => vk::Format::ASTC_12X12_UNORM_BLOCK,
            Format::ASTC_12X12_Srgb_Block => vk::Format::ASTC_12X12_SRGB_BLOCK,
            Format::ASTC_4X4_Sfloat_Block => vk::Format::ASTC_4X4_SFLOAT_BLOCK,
            Format::ASTC_5X4_Sfloat_Block => vk::Format::ASTC_5X4_SFLOAT_BLOCK,
            Format::ASTC_5X5_Sfloat_Block => vk::Format::ASTC_5X5_SFLOAT_BLOCK,
            Format::ASTC_6X5_Sfloat_Block => vk::Format::ASTC_6X5_SFLOAT_BLOCK,
            Format::ASTC_6X6_Sfloat_Block => vk::Format::ASTC_6X6_SFLOAT_BLOCK,
            Format::ASTC_8X5_Sfloat_Block => vk::Format::ASTC_8X5_SFLOAT_BLOCK,
            Format::ASTC_8X6_Sfloat_Block => vk::Format::ASTC_8X6_SFLOAT_BLOCK,
            Format::ASTC_8X8_Sfloat_Block => vk::Format::ASTC_8X8_SFLOAT_BLOCK,
            Format::ASTC_10X5_Sfloat_Block => vk::Format::ASTC_10X5_SFLOAT_BLOCK,
            Format::ASTC_10X6_Sfloat_Block => vk::Format::ASTC_10X6_SFLOAT_BLOCK,
            Format::ASTC_10X8_Sfloat_Block => vk::Format::ASTC_10X8_SFLOAT_BLOCK,
            Format::ASTC_10X10_Sfloat_Block => vk::Format::ASTC_10X10_SFLOAT_BLOCK,
            Format::ASTC_12X10_Sfloat_Block => vk::Format::ASTC_12X10_SFLOAT_BLOCK,
            Format::ASTC_12X12_Sfloat_Block => vk::Format::ASTC_12X12_SFLOAT_BLOCK,
            Format::G8B8G8R8_422_Unorm => vk::Format::G8B8G8R8_422_UNORM,
            Format::B8G8R8G8_422_Unorm => vk::Format::B8G8R8G8_422_UNORM,
            Format::G8_B8_R8_3PLANE_420_Unorm => vk::Format::G8_B8_R8_3PLANE_420_UNORM,
            Format::G8_B8R8_2PLANE_420_Unorm => vk::Format::G8_B8R8_2PLANE_420_UNORM,
            Format::G8_B8_R8_3PLANE_422_Unorm => vk::Format::G8_B8_R8_3PLANE_422_UNORM,
            Format::G8_B8R8_2PLANE_422_Unorm => vk::Format::G8_B8R8_2PLANE_422_UNORM,
            Format::G8_B8_R8_3PLANE_444_Unorm => vk::Format::G8_B8_R8_3PLANE_444_UNORM,
            Format::R10X6_Unorm_Pack16 => vk::Format::R10X6_UNORM_PACK16,
            Format::R10X6G10X6_Unorm_2PACK16 => vk::Format::R10X6G10X6_UNORM_2PACK16,
            Format::R10X6G10X6B10X6A10X6_Unorm_4PACK16 => {
                vk::Format::R10X6G10X6B10X6A10X6_UNORM_4PACK16
            }
            Format::G10X6B10X6G10X6R10X6_422_Unorm_4PACK16 => {
                vk::Format::G10X6B10X6G10X6R10X6_422_UNORM_4PACK16
            }
            Format::B10X6G10X6R10X6G10X6_422_Unorm_4PACK16 => {
                vk::Format::B10X6G10X6R10X6G10X6_422_UNORM_4PACK16
            }
            Format::G10X6_B10X6_R10X6_3PLANE_420_Unorm_3PACK16 => {
                vk::Format::G10X6_B10X6_R10X6_3PLANE_420_UNORM_3PACK16
            }
            Format::G10X6_B10X6R10X6_2PLANE_420_Unorm_3PACK16 => {
                vk::Format::G10X6_B10X6R10X6_2PLANE_420_UNORM_3PACK16
            }
            Format::G10X6_B10X6_R10X6_3PLANE_422_Unorm_3PACK16 => {
                vk::Format::G10X6_B10X6_R10X6_3PLANE_422_UNORM_3PACK16
            }
            Format::G10X6_B10X6R10X6_2PLANE_422_Unorm_3PACK16 => {
                vk::Format::G10X6_B10X6R10X6_2PLANE_422_UNORM_3PACK16
            }
            Format::G10X6_B10X6_R10X6_3PLANE_444_Unorm_3PACK16 => {
                vk::Format::G10X6_B10X6_R10X6_3PLANE_444_UNORM_3PACK16
            }
            Format::R12X4_Unorm_Pack16 => vk::Format::R12X4_UNORM_PACK16,
            Format::R12X4G12X4_Unorm_2PACK16 => vk::Format::R12X4G12X4_UNORM_2PACK16,
            Format::R12X4G12X4B12X4A12X4_Unorm_4PACK16 => {
                vk::Format::R12X4G12X4B12X4A12X4_UNORM_4PACK16
            }
            Format::G12X4B12X4G12X4R12X4_422_Unorm_4PACK16 => {
                vk::Format::G12X4B12X4G12X4R12X4_422_UNORM_4PACK16
            }
            Format::B12X4G12X4R12X4G12X4_422_Unorm_4PACK16 => {
                vk::Format::B12X4G12X4R12X4G12X4_422_UNORM_4PACK16
            }
            Format::G12X4_B12X4_R12X4_3PLANE_420_Unorm_3PACK16 => {
                vk::Format::G12X4_B12X4_R12X4_3PLANE_420_UNORM_3PACK16
            }
            Format::G12X4_B12X4R12X4_2PLANE_420_Unorm_3PACK16 => {
                vk::Format::G12X4_B12X4R12X4_2PLANE_420_UNORM_3PACK16
            }
            Format::G12X4_B12X4_R12X4_3PLANE_422_Unorm_3PACK16 => {
                vk::Format::G12X4_B12X4_R12X4_3PLANE_422_UNORM_3PACK16
            }
            Format::G12X4_B12X4R12X4_2PLANE_422_Unorm_3PACK16 => {
                vk::Format::G12X4_B12X4R12X4_2PLANE_422_UNORM_3PACK16
            }
            Format::G12X4_B12X4_R12X4_3PLANE_444_Unorm_3PACK16 => {
                vk::Format::G12X4_B12X4_R12X4_3PLANE_444_UNORM_3PACK16
            }
            Format::G16B16G16R16_422_Unorm => vk::Format::G16B16G16R16_422_UNORM,
            Format::B16G16R16G16_422_Unorm => vk::Format::B16G16R16G16_422_UNORM,
            Format::G16_B16_R16_3PLANE_420_Unorm => vk::Format::G16_B16_R16_3PLANE_420_UNORM,
            Format::G16_B16R16_2PLANE_420_Unorm => vk::Format::G16_B16R16_2PLANE_420_UNORM,
            Format::G16_B16_R16_3PLANE_422_Unorm => vk::Format::G16_B16_R16_3PLANE_422_UNORM,
            Format::G16_B16R16_2PLANE_422_Unorm => vk::Format::G16_B16R16_2PLANE_422_UNORM,
            Format::G16_B16_R16_3PLANE_444_Unorm => vk::Format::G16_B16_R16_3PLANE_444_UNORM,
            Format::G8_B8R8_2PLANE_444_Unorm => vk::Format::G8_B8R8_2PLANE_444_UNORM,
            Format::G10X6_B10X6R10X6_2PLANE_444_Unorm_3PACK16 => {
                vk::Format::G10X6_B10X6R10X6_2PLANE_444_UNORM_3PACK16
            }
            Format::G12X4_B12X4R12X4_2PLANE_444_Unorm_3PACK16 => {
                vk::Format::G12X4_B12X4R12X4_2PLANE_444_UNORM_3PACK16
            }
            Format::G16_B16R16_2PLANE_444_Unorm => vk::Format::G16_B16R16_2PLANE_444_UNORM,
            Format::A4R4G4B4_Unorm_Pack16 => vk::Format::A4R4G4B4_UNORM_PACK16,
            Format::A4B4G4R4_Unorm_Pack16 => vk::Format::A4B4G4R4_UNORM_PACK16,
            Format::A1B5G5R5_Unorm_Pack16 => vk::Format::A1B5G5R5_UNORM_PACK16,
            Format::A8_Unorm => vk::Format::A8_UNORM,
        }
    }
}

impl From<vk::Format> for Format {
    /// Unrecognized `vk::Format` values map to [`Format::Undefined`].
    fn from(value: vk::Format) -> Self {
        match value {
            vk::Format::UNDEFINED => Format::Undefined,
            vk::Format::R4G4_UNORM_PACK8 => Format::R4G4_Unorm_Pack8,
            vk::Format::R4G4B4A4_UNORM_PACK16 => Format::R4G4B4A4_Unorm_Pack16,
            vk::Format::B4G4R4A4_UNORM_PACK16 => Format::B4G4R4A4_Unorm_Pack16,
            vk::Format::R5G6B5_UNORM_PACK16 => Format::R5G6B5_Unorm_Pack16,
            vk::Format::B5G6R5_UNORM_PACK16 => Format::B5G6R5_Unorm_Pack16,
            vk::Format::R5G5B5A1_UNORM_PACK16 => Format::R5G5B5A1_Unorm_Pack16,
            vk::Format::B5G5R5A1_UNORM_PACK16 => Format::B5G5R5A1_Unorm_Pack16,
            vk::Format::A1R5G5B5_UNORM_PACK16 => Format::A1R5G5B5_Unorm_Pack16,
            vk::Format::R8_UNORM => Format::R8_Unorm,
            vk::Format::R8_SNORM => Format::R8_Snorm,
            vk::Format::R8_USCALED => Format::R8_Uscaled,
            vk::Format::R8_SSCALED => Format::R8_Sscaled,
            vk::Format::R8_UINT => Format::R8_Uint,
            vk::Format::R8_SINT => Format::R8_Sint,
            vk::Format::R8_SRGB => Format::R8_Srgb,
            vk::Format::R8G8_UNORM => Format::R8G8_Unorm,
            vk::Format::R8G8_SNORM => Format::R8G8_Snorm,
            vk::Format::R8G8_USCALED => Format::R8G8_Uscaled,
            vk::Format::R8G8_SSCALED => Format::R8G8_Sscaled,
            vk::Format::R8G8_UINT => Format::R8G8_Uint,
            vk::Format::R8G8_SINT => Format::R8G8_Sint,
            vk::Format::R8G8_SRGB => Format::R8G8_Srgb,
            vk::Format::R8G8B8_UNORM => Format::R8G8B8_Unorm,
            vk::Format::R8G8B8_SNORM => Format::R8G8B8_Snorm,
            vk::Format::R8G8B8_USCALED => Format::R8G8B8_Uscaled,
            vk::Format::R8G8B8_SSCALED => Format::R8G8B8_Sscaled,
            vk::Format::R8G8B8_UINT => Format::R8G8B8_Uint,
            vk::Format::R8G8B8_SINT => Format::R8G8B8_Sint,
            vk::Format::R8G8B8_SRGB => Format::R8G8B8_Srgb,
            vk::Format::B8G8R8_UNORM => Format::B8G8R8_Unorm,
            vk::Format::B8G8R8_SNORM => Format::B8G8R8_Snorm,
            vk::Format::B8G8R8_USCALED => Format::B8G8R8_Uscaled,
            vk::Format::B8G8R8_SSCALED => Format::B8G8R8_Sscaled,
            vk::Format::B8G8R8_UINT => Format::B8G8R8_Uint,
            vk::Format::B8G8R8_SINT => Format::B8G8R8_Sint,
            vk::Format::B8G8R8_SRGB => Format::B8G8R8_Srgb,
            vk::Format::R8G8B8A8_UNORM => Format::R8G8B8A8_Unorm,
            vk::Format::R8G8B8A8_SNORM => Format::R8G8B8A8_Snorm,
            vk::Format::R8G8B8A8_USCALED => Format::R8G8B8A8_Uscaled,
            vk::Format::R8G8B8A8_SSCALED => Format::R8G8B8A8_Sscaled,
            vk::Format::R8G8B8A8_UINT => Format::R8G8B8A8_Uint,
            vk::Format::R8G8B8A8_SINT => Format::R8G8B8A8_Sint,
            vk::Format::R8G8B8A8_SRGB => Format::R8G8B8A8_Srgb,
            vk::Format::B8G8R8A8_UNORM => Format::B8G8R8A8_Unorm,
            vk::Format::B8G8R8A8_SNORM => Format::B8G8R8A8_Snorm,
            vk::Format::B8G8R8A8_USCALED => Format::B8G8R8A8_Uscaled,
            vk::Format::B8G8R8A8_SSCALED => Format::B8G8R8A8_Sscaled,
            vk::Format::B8G8R8A8_UINT => Format::B8G8R8A8_Uint,
            vk::Format::B8G8R8A8_SINT => Format::B8G8R8A8_Sint,
            vk::Format::B8G8R8A8_SRGB => Format::B8G8R8A8_Srgb,
            vk::Format::A8B8G8R8_UNORM_PACK32 => Format::A8B8G8R8_Unorm_Pack32,
            vk::Format::A8B8G8R8_SNORM_PACK32 => Format::A8B8G8R8_Snorm_Pack32,
            vk::Format::A8B8G8R8_USCALED_PACK32 => Format::A8B8G8R8_Uscaled_Pack32,
            vk::Format::A8B8G8R8_SSCALED_PACK32 => Format::A8B8G8R8_Sscaled_Pack32,
            vk::Format::A8B8G8R8_UINT_PACK32 => Format::A8B8G8R8_Uint_Pack32,
            vk::Format::A8B8G8R8_SINT_PACK32 => Format::A8B8G8R8_Sint_Pack32,
            vk::Format::A8B8G8R8_SRGB_PACK32 => Format::A8B8G8R8_Srgb_Pack32,
            vk::Format::A2R10G10B10_UNORM_PACK32 => Format::A2R10G10B10_Unorm_Pack32,
            vk::Format::A2R10G10B10_SNORM_PACK32 => Format::A2R10G10B10_Snorm_Pack32,
            vk::Format::A2R10G10B10_USCALED_PACK32 => Format::A2R10G10B10_Uscaled_Pack32,
            vk::Format::A2R10G10B10_SSCALED_PACK32 => Format::A2R10G10B10_Sscaled_Pack32,
            vk::Format::A2R10G10B10_UINT_PACK32 => Format::A2R10G10B10_Uint_Pack32,
            vk::Format::A2R10G10B10_SINT_PACK32 => Format::A2R10G10B10_Sint_Pack32,
            vk::Format::A2B10G10R10_UNORM_PACK32 => Format::A2B10G10R10_Unorm_Pack32,
            vk::Format::A2B10G10R10_SNORM_PACK32 => Format::A2B10G10R10_Snorm_Pack32,
            vk::Format::A2B10G10R10_USCALED_PACK32 => Format::A2B10G10R10_Uscaled_Pack32,
            vk::Format::A2B10G10R10_SSCALED_PACK32 => Format::A2B10G10R10_Sscaled_Pack32,
            vk::Format::A2B10G10R10_UINT_PACK32 => Format::A2B10G10R10_Uint_Pack32,
            vk::Format::A2B10G10R10_SINT_PACK32 => Format::A2B10G10R10_Sint_Pack32,
            vk::Format::R16_UNORM => Format::R16_Unorm,
            vk::Format::R16_SNORM => Format::R16_Snorm,
            vk::Format::R16_USCALED => Format::R16_Uscaled,
            vk::Format::R16_SSCALED => Format::R16_Sscaled,
            vk::Format::R16_UINT => Format::R16_Uint,
            vk::Format::R16_SINT => Format::R16_Sint,
            vk::Format::R16_SFLOAT => Format::R16_Sfloat,
            vk::Format::R16G16_UNORM => Format::R16G16_Unorm,
            vk::Format::R16G16_SNORM => Format::R16G16_Snorm,
            vk::Format::R16G16_USCALED => Format::R16G16_Uscaled,
            vk::Format::R16G16_SSCALED => Format::R16G16_Sscaled,
            vk::Format::R16G16_UINT => Format::R16G16_Uint,
            vk::Format::R16G16_SINT => Format::R16G16_Sint,
            vk::Format::R16G16_SFLOAT => Format::R16G16_Sfloat,
            vk::Format::R16G16B16_UNORM => Format::R16G16B16_Unorm,
            vk::Format::R16G16B16_SNORM => Format::R16G16B16_Snorm,
            vk::Format::R16G16B16_USCALED => Format::R16G16B16_Uscaled,
            vk::Format::R16G16B16_SSCALED => Format::R16G16B16_Sscaled,
            vk::Format::R16G16B16_UINT => Format::R16G16B16_Uint,
            vk::Format::R16G16B16_SINT => Format::R16G16B16_Sint,
            vk::Format::R16G16B16_SFLOAT => Format::R16G16B16_Sfloat,
            vk::Format::R16G16B16A16_UNORM => Format::R16G16B16A16_Unorm,
            vk::Format::R16G16B16A16_SNORM => Format::R16G16B16A16_Snorm,
            vk::Format::R16G16B16A16_USCALED => Format::R16G16B16A16_Uscaled,
            vk::Format::R16G16B16A16_SSCALED => Format::R16G16B16A16_Sscaled,
            vk::Format::R16G16B16A16_UINT => Format::R16G16B16A16_Uint,
            vk::Format::R16G16B16A16_SINT => Format::R16G16B16A16_Sint,
            vk::Format::R16G16B16A16_SFLOAT => Format::R16G16B16A16_Sfloat,
            vk::Format::R32_UINT => Format::R32_Uint,
            vk::Format::R32_SINT => Format::R32_Sint,
            vk::Format::R32_SFLOAT => Format::R32_Sfloat,
            vk::Format::R32G32_UINT => Format::R32G32_Uint,
            vk::Format::R32G32_SINT => Format::R32G32_Sint,
            vk::Format::R32G32_SFLOAT => Format::R32G32_Sfloat,
            vk::Format::R32G32B32_UINT => Format::R32G32B32_Uint,
            vk::Format::R32G32B32_SINT => Format::R32G32B32_Sint,
            vk::Format::R32G32B32_SFLOAT => Format::R32G32B32_Sfloat,
            vk::Format::R32G32B32A32_UINT => Format::R32G32B32A32_Uint,
            vk::Format::R32G32B32A32_SINT => Format::R32G32B32A32_Sint,
            vk::Format::R32G32B32A32_SFLOAT => Format::R32G32B32A32_Sfloat,
            vk::Format::R64_UINT => Format::R64_Uint,
            vk::Format::R64_SINT => Format::R64_Sint,
            vk::Format::R64_SFLOAT => Format::R64_Sfloat,
            vk::Format::R64G64_UINT => Format::R64G64_Uint,
            vk::Format::R64G64_SINT => Format::R64G64_Sint,
            vk::Format::R64G64_SFLOAT => Format::R64G64_Sfloat,
            vk::Format::R64G64B64_UINT => Format::R64G64B64_Uint,
            vk::Format::R64G64B64_SINT => Format::R64G64B64_Sint,
            vk::Format::R64G64B64_SFLOAT => Format::R64G64B64_Sfloat,
            vk::Format::R64G64B64A64_UINT => Format::R64G64B64A64_Uint,
            vk::Format::R64G64B64A64_SINT => Format::R64G64B64A64_Sint,
            vk::Format::R64G64B64A64_SFLOAT => Format::R64G64B64A64_Sfloat,
            vk::Format::B10G11R11_UFLOAT_PACK32 => Format::B10G11R11_Ufloat_Pack32,
            vk::Format::E5B9G9R9_UFLOAT_PACK32 => Format::E5B9G9R9_Ufloat_Pack32,
            vk::Format::D16_UNORM => Format::D16_Unorm,
            vk::Format::X8_D24_UNORM_PACK32 => Format::X8_D24_Unorm_Pack32,
            vk::Format::D32_SFLOAT => Format::D32_Sfloat,
            vk::Format::S8_UINT => Format::S8_Uint,
            vk::Format::D16_UNORM_S8_UINT => Format::D16_Unorm_S8_Uint,
            vk::Format::D24_UNORM_S8_UINT => Format::D24_Unorm_S8_Uint,
            vk::Format::D32_SFLOAT_S8_UINT => Format::D32_Sfloat_S8_Uint,
            vk::Format::BC1_RGB_UNORM_BLOCK => Format::BC1_RGB_Unorm_Block,
            vk::Format::BC1_RGB_SRGB_BLOCK => Format::BC1_RGB_Srgb_Block,
            vk::Format::BC1_RGBA_UNORM_BLOCK => Format::BC1_RGBA_Unorm_Block,
            vk::Format::BC1_RGBA_SRGB_BLOCK => Format::BC1_RGBA_Srgb_Block,
            vk::Format::BC2_UNORM_BLOCK => Format::BC2_Unorm_Block,
            vk::Format::BC2_SRGB_BLOCK => Format::BC2_Srgb_Block,
            vk::Format::BC3_UNORM_BLOCK => Format::BC3_Unorm_Block,
            vk::Format::BC3_SRGB_BLOCK => Format::BC3_Srgb_Block,
            vk::Format::BC4_UNORM_BLOCK => Format::BC4_Unorm_Block,
            vk::Format::BC4_SNORM_BLOCK => Format::BC4_Snorm_Block,
            vk::Format::BC5_UNORM_BLOCK => Format::BC5_Unorm_Block,
            vk::Format::BC5_SNORM_BLOCK => Format::BC5_Snorm_Block,
            vk::Format::BC6H_UFLOAT_BLOCK => Format::BC6H_Ufloat_Block,
            vk::Format::BC6H_SFLOAT_BLOCK => Format::BC6H_Sfloat_Block,
            vk::Format::BC7_UNORM_BLOCK => Format::BC7_Unorm_Block,
            vk::Format::BC7_SRGB_BLOCK => Format::BC7_Srgb_Block,
            vk::Format::ETC2_R8G8B8_UNORM_BLOCK => Format::ETC2_R8G8B8_Unorm_Block,
            vk::Format::ETC2_R8G8B8_SRGB_BLOCK => Format::ETC2_R8G8B8_Srgb_Block,
            vk::Format::ETC2_R8G8B8A1_UNORM_BLOCK => Format::ETC2_R8G8B8A1_Unorm_Block,
            vk::Format::ETC2_R8G8B8A1_SRGB_BLOCK => Format::ETC2_R8G8B8A1_Srgb_Block,
            vk::Format::ETC2_R8G8B8A8_UNORM_BLOCK => Format::ETC2_R8G8B8A8_Unorm_Block,
            vk::Format::ETC2_R8G8B8A8_SRGB_BLOCK => Format::ETC2_R8G8B8A8_Srgb_Block,
            vk::Format::EAC_R11_UNORM_BLOCK => Format::EAC_R11_Unorm_Block,
            vk::Format::EAC_R11_SNORM_BLOCK => Format::EAC_R11_Snorm_Block,
            vk::Format::EAC_R11G11_UNORM_BLOCK => Format::EAC_R11G11_Unorm_Block,
            vk::Format::EAC_R11G11_SNORM_BLOCK => Format::EAC_R11G11_Snorm_Block,
            vk::Format::ASTC_4X4_UNORM_BLOCK => Format::ASTC_4X4_Unorm_Block,
            vk::Format::ASTC_4X4_SRGB_BLOCK => Format::ASTC_4X4_Srgb_Block,
            vk::Format::ASTC_5X4_UNORM_BLOCK => Format::ASTC_5X4_Unorm_Block,
            vk::Format::ASTC_5X4_SRGB_BLOCK => Format::ASTC_5X4_Srgb_Block,
            vk::Format::ASTC_5X5_UNORM_BLOCK => Format::ASTC_5X5_Unorm_Block,
            vk::Format::ASTC_5X5_SRGB_BLOCK => Format::ASTC_5X5_Srgb_Block,
            vk::Format::ASTC_6X5_UNORM_BLOCK => Format::ASTC_6X5_Unorm_Block,
            vk::Format::ASTC_6X5_SRGB_BLOCK => Format::ASTC_6X5_Srgb_Block,
            vk::Format::ASTC_6X6_UNORM_BLOCK => Format::ASTC_6X6_Unorm_Block,
            vk::Format::ASTC_6X6_SRGB_BLOCK => Format::ASTC_6X6_Srgb_Block,
            vk::Format::ASTC_8X5_UNORM_BLOCK => Format::ASTC_8X5_Unorm_Block,
            vk::Format::ASTC_8X5_SRGB_BLOCK => Format::ASTC_8X5_Srgb_Block,
            vk::Format::ASTC_8X6_UNORM_BLOCK => Format::ASTC_8X6_Unorm_Block,
            vk::Format::ASTC_8X6_SRGB_BLOCK => Format::ASTC_8X6_Srgb_Block,
            vk::Format::ASTC_8X8_UNORM_BLOCK => Format::ASTC_8X8_Unorm_Block,
            vk::Format::ASTC_8X8_SRGB_BLOCK => Format::ASTC_8X8_Srgb_Block,
            vk::Format::ASTC_10X5_UNORM_BLOCK => Format::ASTC_10X5_Unorm_Block,
            vk::Format::ASTC_10X5_SRGB_BLOCK => Format::ASTC_10X5_Srgb_Block,
            vk::Format::ASTC_10X6_UNORM_BLOCK => Format::ASTC_10X6_Unorm_Block,
            vk::Format::ASTC_10X6_SRGB_BLOCK => Format::ASTC_10X6_Srgb_Block,
            vk::Format::ASTC_10X8_UNORM_BLOCK => Format::ASTC_10X8_Unorm_Block,
            vk::Format::ASTC_10X8_SRGB_BLOCK => Format::ASTC_10X8_Srgb_Block,
            vk::Format::ASTC_10X10_UNORM_BLOCK => Format::ASTC_10X10_Unorm_Block,
            vk::Format::ASTC_10X10_SRGB_BLOCK => Format::ASTC_10X10_Srgb_Block,
            vk::Format::ASTC_12X10_UNORM_BLOCK => Format::ASTC_12X10_Unorm_Block,
            vk::Format::ASTC_12X10_SRGB_BLOCK => Format::ASTC_12X10_Srgb_Block,
            vk::Format::ASTC_12X12_UNORM_BLOCK => Format::ASTC_12X12_Unorm_Block,
            vk::Format::ASTC_12X12_SRGB_BLOCK => Format::ASTC_12X12_Srgb_Block,
            vk::Format::ASTC_4X4_SFLOAT_BLOCK => Format::ASTC_4X4_Sfloat_Block,
            vk::Format::ASTC_5X4_SFLOAT_BLOCK => Format::ASTC_5X4_Sfloat_Block,
            vk::Format::ASTC_5X5_SFLOAT_BLOCK => Format::ASTC_5X5_Sfloat_Block,
            vk::Format::ASTC_6X5_SFLOAT_BLOCK => Format::ASTC_6X5_Sfloat_Block,
            vk::Format::ASTC_6X6_SFLOAT_BLOCK => Format::ASTC_6X6_Sfloat_Block,
            vk::Format::ASTC_8X5_SFLOAT_BLOCK => Format::ASTC_8X5_Sfloat_Block,
            vk::Format::ASTC_8X6_SFLOAT_BLOCK => Format::ASTC_8X6_Sfloat_Block,
            vk::Format::ASTC_8X8_SFLOAT_BLOCK => Format::ASTC_8X8_Sfloat_Block,
            vk::Format::ASTC_10X5_SFLOAT_BLOCK => Format::ASTC_10X5_Sfloat_Block,
            vk::Format::ASTC_10X6_SFLOAT_BLOCK => Format::ASTC_10X6_Sfloat_Block,
            vk::Format::ASTC_10X8_SFLOAT_BLOCK => Format::ASTC_10X8_Sfloat_Block,
            vk::Format::ASTC_10X10_SFLOAT_BLOCK => Format::ASTC_10X10_Sfloat_Block,
            vk::Format::ASTC_12X10_SFLOAT_BLOCK => Format::ASTC_12X10_Sfloat_Block,
            vk::Format::ASTC_12X12_SFLOAT_BLOCK => Format::ASTC_12X12_Sfloat_Block,
            vk::Format::G8B8G8R8_422_UNORM => Format::G8B8G8R8_422_Unorm,
            vk::Format::B8G8R8G8_422_UNORM => Format::B8G8R8G8_422_Unorm,
            vk::Format::G8_B8_R8_3PLANE_420_UNORM => Format::G8_B8_R8_3PLANE_420_Unorm,
            vk::Format::G8_B8R8_2PLANE_420_UNORM => Format::G8_B8R8_2PLANE_420_Unorm,
            vk::Format::G8_B8_R8_3PLANE_422_UNORM => Format::G8_B8_R8_3PLANE_422_Unorm,
            vk::Format::G8_B8R8_2PLANE_422_UNORM => Format::G8_B8R8_2PLANE_422_Unorm,
            vk::Format::G8_B8_R8_3PLANE_444_UNORM => Format::G8_B8_R8_3PLANE_444_Unorm,
            vk::Format::R10X6_UNORM_PACK16 => Format::R10X6_Unorm_Pack16,
            vk::Format::R10X6G10X6_UNORM_2PACK16 => Format::R10X6G10X6_Unorm_2PACK16,
            vk::Format::R10X6G10X6B10X6A10X6_UNORM_4PACK16 => {
                Format::R10X6G10X6B10X6A10X6_Unorm_4PACK16
            }
            vk::Format::G10X6B10X6G10X6R10X6_422_UNORM_4PACK16 => {
                Format::G10X6B10X6G10X6R10X6_422_Unorm_4PACK16
            }
            vk::Format::B10X6G10X6R10X6G10X6_422_UNORM_4PACK16 => {
                Format::B10X6G10X6R10X6G10X6_422_Unorm_4PACK16
            }
            vk::Format::G10X6_B10X6_R10X6_3PLANE_420_UNORM_3PACK16 => {
                Format::G10X6_B10X6_R10X6_3PLANE_420_Unorm_3PACK16
            }
            vk::Format::G10X6_B10X6R10X6_2PLANE_420_UNORM_3PACK16 => {
                Format::G10X6_B10X6R10X6_2PLANE_420_Unorm_3PACK16
            }
            vk::Format::G10X6_B10X6_R10X6_3PLANE_422_UNORM_3PACK16 => {
                Format::G10X6_B10X6_R10X6_3PLANE_422_Unorm_3PACK16
            }
            vk::Format::G10X6_B10X6R10X6_2PLANE_422_UNORM_3PACK16 => {
                Format::G10X6_B10X6R10X6_2PLANE_422_Unorm_3PACK16
            }
            vk::Format::G10X6_B10X6_R10X6_3PLANE_444_UNORM_3PACK16 => {
                Format::G10X6_B10X6_R10X6_3PLANE_444_Unorm_3PACK16
            }
            vk::Format::R12X4_UNORM_PACK16 => Format::R12X4_Unorm_Pack16,
            vk::Format::R12X4G12X4_UNORM_2PACK16 => Format::R12X4G12X4_Unorm_2PACK16,
            vk::Format::R12X4G12X4B12X4A12X4_UNORM_4PACK16 => {
                Format::R12X4G12X4B12X4A12X4_Unorm_4PACK16
            }
            vk::Format::G12X4B12X4G12X4R12X4_422_UNORM_4PACK16 => {
                Format::G12X4B12X4G12X4R12X4_422_Unorm_4PACK16
            }
            vk::Format::B12X4G12X4R12X4G12X4_422_UNORM_4PACK16 => {
                Format::B12X4G12X4R12X4G12X4_422_Unorm_4PACK16
            }
            vk::Format::G12X4_B12X4_R12X4_3PLANE_420_UNORM_3PACK16 => {
                Format::G12X4_B12X4_R12X4_3PLANE_420_Unorm_3PACK16
            }
            vk::Format::G12X4_B12X4R12X4_2PLANE_420_UNORM_3PACK16 => {
                Format::G12X4_B12X4R12X4_2PLANE_420_Unorm_3PACK16
            }
            vk::Format::G12X4_B12X4_R12X4_3PLANE_422_UNORM_3PACK16 => {
                Format::G12X4_B12X4_R12X4_3PLANE_422_Unorm_3PACK16
            }
            vk::Format::G12X4_B12X4R12X4_2PLANE_422_UNORM_3PACK16 => {
                Format::G12X4_B12X4R12X4_2PLANE_422_Unorm_3PACK16
            }
            vk::Format::G12X4_B12X4_R12X4_3PLANE_444_UNORM_3PACK16 => {
                Format::G12X4_B12X4_R12X4_3PLANE_444_Unorm_3PACK16
            }
            vk::Format::G16B16G16R16_422_UNORM => Format::G16B16G16R16_422_Unorm,
            vk::Format::B16G16R16G16_422_UNORM => Format::B16G16R16G16_422_Unorm,
            vk::Format::G16_B16_R16_3PLANE_420_UNORM => Format::G16_B16_R16_3PLANE_420_Unorm,
            vk::Format::G16_B16R16_2PLANE_420_UNORM => Format::G16_B16R16_2PLANE_420_Unorm,
            vk::Format::G16_B16_R16_3PLANE_422_UNORM => Format::G16_B16_R16_3PLANE_422_Unorm,
            vk::Format::G16_B16R16_2PLANE_422_UNORM => Format::G16_B16R16_2PLANE_422_Unorm,
            vk::Format::G16_B16_R16_3PLANE_444_UNORM => Format::G16_B16_R16_3PLANE_444_Unorm,
            vk::Format::G8_B8R8_2PLANE_444_UNORM => Format::G8_B8R8_2PLANE_444_Unorm,
            vk::Format::G10X6_B10X6R10X6_2PLANE_444_UNORM_3PACK16 => {
                Format::G10X6_B10X6R10X6_2PLANE_444_Unorm_3PACK16
            }
            vk::Format::G12X4_B12X4R12X4_2PLANE_444_UNORM_3PACK16 => {
                Format::G12X4_B12X4R12X4_2PLANE_444_Unorm_3PACK16
            }
            vk::Format::G16_B16R16_2PLANE_444_UNORM => Format::G16_B16R16_2PLANE_444_Unorm,
            vk::Format::A4R4G4B4_UNORM_PACK16 => Format::A4R4G4B4_Unorm_Pack16,
            vk::Format::A4B4G4R4_UNORM_PACK16 => Format::A4B4G4R4_Unorm_Pack16,
            vk::Format::A1B5G5R5_UNORM_PACK16 => Format::A1B5G5R5_Unorm_Pack16,
            vk::Format::A8_UNORM => Format::A8_Unorm,
            _ => Format::Undefined,
        }
    }
}

impl Format {
    /// Returns true if the format stores sRGB-encoded normalized values (`*_SRGB`).
    pub const fn is_srgb(&self) -> bool {
        matches!(
            self,
            Format::R8_Srgb
                | Format::R8G8_Srgb
                | Format::R8G8B8_Srgb
                | Format::B8G8R8_Srgb
                | Format::R8G8B8A8_Srgb
                | Format::B8G8R8A8_Srgb
                | Format::A8B8G8R8_Srgb_Pack32
                | Format::BC1_RGB_Srgb_Block
                | Format::BC1_RGBA_Srgb_Block
                | Format::BC2_Srgb_Block
                | Format::BC3_Srgb_Block
                | Format::BC7_Srgb_Block
                | Format::ETC2_R8G8B8_Srgb_Block
                | Format::ETC2_R8G8B8A1_Srgb_Block
                | Format::ETC2_R8G8B8A8_Srgb_Block
                | Format::ASTC_4X4_Srgb_Block
                | Format::ASTC_5X4_Srgb_Block
                | Format::ASTC_5X5_Srgb_Block
                | Format::ASTC_6X5_Srgb_Block
                | Format::ASTC_6X6_Srgb_Block
                | Format::ASTC_8X5_Srgb_Block
                | Format::ASTC_8X6_Srgb_Block
                | Format::ASTC_8X8_Srgb_Block
                | Format::ASTC_10X5_Srgb_Block
                | Format::ASTC_10X6_Srgb_Block
                | Format::ASTC_10X8_Srgb_Block
                | Format::ASTC_10X10_Srgb_Block
                | Format::ASTC_12X10_Srgb_Block
                | Format::ASTC_12X12_Srgb_Block
        )
    }

    /// Returns true if the format stores unsigned normalized values (`*_UNORM`), including depth and multi-planar formats.
    pub const fn is_unorm(&self) -> bool {
        matches!(
            self,
            Format::R4G4_Unorm_Pack8
                | Format::R4G4B4A4_Unorm_Pack16
                | Format::B4G4R4A4_Unorm_Pack16
                | Format::R5G6B5_Unorm_Pack16
                | Format::B5G6R5_Unorm_Pack16
                | Format::R5G5B5A1_Unorm_Pack16
                | Format::B5G5R5A1_Unorm_Pack16
                | Format::A1R5G5B5_Unorm_Pack16
                | Format::R8_Unorm
                | Format::R8G8_Unorm
                | Format::R8G8B8_Unorm
                | Format::B8G8R8_Unorm
                | Format::R8G8B8A8_Unorm
                | Format::B8G8R8A8_Unorm
                | Format::A8B8G8R8_Unorm_Pack32
                | Format::A2R10G10B10_Unorm_Pack32
                | Format::A2B10G10R10_Unorm_Pack32
                | Format::R16_Unorm
                | Format::R16G16_Unorm
                | Format::R16G16B16_Unorm
                | Format::R16G16B16A16_Unorm
                | Format::D16_Unorm
                | Format::X8_D24_Unorm_Pack32
                | Format::D16_Unorm_S8_Uint
                | Format::D24_Unorm_S8_Uint
                | Format::BC1_RGB_Unorm_Block
                | Format::BC1_RGBA_Unorm_Block
                | Format::BC2_Unorm_Block
                | Format::BC3_Unorm_Block
                | Format::BC4_Unorm_Block
                | Format::BC5_Unorm_Block
                | Format::BC7_Unorm_Block
                | Format::ETC2_R8G8B8_Unorm_Block
                | Format::ETC2_R8G8B8A1_Unorm_Block
                | Format::ETC2_R8G8B8A8_Unorm_Block
                | Format::EAC_R11_Unorm_Block
                | Format::EAC_R11G11_Unorm_Block
                | Format::ASTC_4X4_Unorm_Block
                | Format::ASTC_5X4_Unorm_Block
                | Format::ASTC_5X5_Unorm_Block
                | Format::ASTC_6X5_Unorm_Block
                | Format::ASTC_6X6_Unorm_Block
                | Format::ASTC_8X5_Unorm_Block
                | Format::ASTC_8X6_Unorm_Block
                | Format::ASTC_8X8_Unorm_Block
                | Format::ASTC_10X5_Unorm_Block
                | Format::ASTC_10X6_Unorm_Block
                | Format::ASTC_10X8_Unorm_Block
                | Format::ASTC_10X10_Unorm_Block
                | Format::ASTC_12X10_Unorm_Block
                | Format::ASTC_12X12_Unorm_Block
                | Format::G8B8G8R8_422_Unorm
                | Format::B8G8R8G8_422_Unorm
                | Format::G8_B8_R8_3PLANE_420_Unorm
                | Format::G8_B8R8_2PLANE_420_Unorm
                | Format::G8_B8_R8_3PLANE_422_Unorm
                | Format::G8_B8R8_2PLANE_422_Unorm
                | Format::G8_B8_R8_3PLANE_444_Unorm
                | Format::R10X6_Unorm_Pack16
                | Format::R10X6G10X6_Unorm_2PACK16
                | Format::R10X6G10X6B10X6A10X6_Unorm_4PACK16
                | Format::G10X6B10X6G10X6R10X6_422_Unorm_4PACK16
                | Format::B10X6G10X6R10X6G10X6_422_Unorm_4PACK16
                | Format::G10X6_B10X6_R10X6_3PLANE_420_Unorm_3PACK16
                | Format::G10X6_B10X6R10X6_2PLANE_420_Unorm_3PACK16
                | Format::G10X6_B10X6_R10X6_3PLANE_422_Unorm_3PACK16
                | Format::G10X6_B10X6R10X6_2PLANE_422_Unorm_3PACK16
                | Format::G10X6_B10X6_R10X6_3PLANE_444_Unorm_3PACK16
                | Format::R12X4_Unorm_Pack16
                | Format::R12X4G12X4_Unorm_2PACK16
                | Format::R12X4G12X4B12X4A12X4_Unorm_4PACK16
                | Format::G12X4B12X4G12X4R12X4_422_Unorm_4PACK16
                | Format::B12X4G12X4R12X4G12X4_422_Unorm_4PACK16
                | Format::G12X4_B12X4_R12X4_3PLANE_420_Unorm_3PACK16
                | Format::G12X4_B12X4R12X4_2PLANE_420_Unorm_3PACK16
                | Format::G12X4_B12X4_R12X4_3PLANE_422_Unorm_3PACK16
                | Format::G12X4_B12X4R12X4_2PLANE_422_Unorm_3PACK16
                | Format::G12X4_B12X4_R12X4_3PLANE_444_Unorm_3PACK16
                | Format::G16B16G16R16_422_Unorm
                | Format::B16G16R16G16_422_Unorm
                | Format::G16_B16_R16_3PLANE_420_Unorm
                | Format::G16_B16R16_2PLANE_420_Unorm
                | Format::G16_B16_R16_3PLANE_422_Unorm
                | Format::G16_B16R16_2PLANE_422_Unorm
                | Format::G16_B16_R16_3PLANE_444_Unorm
                | Format::G8_B8R8_2PLANE_444_Unorm
                | Format::G10X6_B10X6R10X6_2PLANE_444_Unorm_3PACK16
                | Format::G12X4_B12X4R12X4_2PLANE_444_Unorm_3PACK16
                | Format::G16_B16R16_2PLANE_444_Unorm
                | Format::A4R4G4B4_Unorm_Pack16
                | Format::A4B4G4R4_Unorm_Pack16
                | Format::A1B5G5R5_Unorm_Pack16
                | Format::A8_Unorm
        )
    }

    /// Returns true if the format stores signed normalized values (`*_SNORM`).
    pub const fn is_snorm(&self) -> bool {
        matches!(
            self,
            Format::R8_Snorm
                | Format::R8G8_Snorm
                | Format::R8G8B8_Snorm
                | Format::B8G8R8_Snorm
                | Format::R8G8B8A8_Snorm
                | Format::B8G8R8A8_Snorm
                | Format::A8B8G8R8_Snorm_Pack32
                | Format::A2R10G10B10_Snorm_Pack32
                | Format::A2B10G10R10_Snorm_Pack32
                | Format::R16_Snorm
                | Format::R16G16_Snorm
                | Format::R16G16B16_Snorm
                | Format::R16G16B16A16_Snorm
                | Format::BC4_Snorm_Block
                | Format::BC5_Snorm_Block
                | Format::EAC_R11_Snorm_Block
                | Format::EAC_R11G11_Snorm_Block
        )
    }
    /// Returns true if the format stores unsigned scaled integers (`*_USCALED`).
    pub const fn is_uscaled(&self) -> bool {
        matches!(
            self,
            Format::R8_Uscaled
                | Format::R8G8_Uscaled
                | Format::R8G8B8_Uscaled
                | Format::B8G8R8_Uscaled
                | Format::R8G8B8A8_Uscaled
                | Format::B8G8R8A8_Uscaled
                | Format::A8B8G8R8_Uscaled_Pack32
                | Format::A2R10G10B10_Uscaled_Pack32
                | Format::A2B10G10R10_Uscaled_Pack32
                | Format::R16_Uscaled
                | Format::R16G16_Uscaled
                | Format::R16G16B16_Uscaled
                | Format::R16G16B16A16_Uscaled
        )
    }

    /// Returns true if the format stores signed scaled integers (`*_SSCALED`).
    pub const fn is_sscaled(&self) -> bool {
        matches!(
            self,
            Format::R8_Sscaled
                | Format::R8G8_Sscaled
                | Format::R8G8B8_Sscaled
                | Format::B8G8R8_Sscaled
                | Format::R8G8B8A8_Sscaled
                | Format::B8G8R8A8_Sscaled
                | Format::A8B8G8R8_Sscaled_Pack32
                | Format::A2R10G10B10_Sscaled_Pack32
                | Format::A2B10G10R10_Sscaled_Pack32
                | Format::R16_Sscaled
                | Format::R16G16_Sscaled
                | Format::R16G16B16_Sscaled
                | Format::R16G16B16A16_Sscaled
        )
    }

    /// Returns true if the format stores signed floating-point values (`*_SFLOAT`), including depth and ASTC HDR formats.
    pub const fn is_sfloat(&self) -> bool {
        matches!(
            self,
            Format::R16_Sfloat
                | Format::R16G16_Sfloat
                | Format::R16G16B16_Sfloat
                | Format::R16G16B16A16_Sfloat
                | Format::R32_Sfloat
                | Format::R32G32_Sfloat
                | Format::R32G32B32_Sfloat
                | Format::R32G32B32A32_Sfloat
                | Format::R64_Sfloat
                | Format::R64G64_Sfloat
                | Format::R64G64B64_Sfloat
                | Format::R64G64B64A64_Sfloat
                | Format::D32_Sfloat
                | Format::D32_Sfloat_S8_Uint
                | Format::BC6H_Sfloat_Block
                | Format::ASTC_4X4_Sfloat_Block
                | Format::ASTC_5X4_Sfloat_Block
                | Format::ASTC_5X5_Sfloat_Block
                | Format::ASTC_6X5_Sfloat_Block
                | Format::ASTC_6X6_Sfloat_Block
                | Format::ASTC_8X5_Sfloat_Block
                | Format::ASTC_8X6_Sfloat_Block
                | Format::ASTC_8X8_Sfloat_Block
                | Format::ASTC_10X5_Sfloat_Block
                | Format::ASTC_10X6_Sfloat_Block
                | Format::ASTC_10X8_Sfloat_Block
                | Format::ASTC_10X10_Sfloat_Block
                | Format::ASTC_12X10_Sfloat_Block
                | Format::ASTC_12X12_Sfloat_Block
        )
    }

    /// Returns true if the format stores unsigned floating-point values (`*_UFLOAT`).
    pub const fn is_ufloat(&self) -> bool {
        matches!(
            self,
            Format::B10G11R11_Ufloat_Pack32
                | Format::E5B9G9R9_Ufloat_Pack32
                | Format::BC6H_Ufloat_Block
        )
    }

    /// Returns true if the format can be used as a depth attachment.
    pub const fn is_depth_format(&self) -> bool {
        matches!(
            self,
            Format::D16_Unorm
                | Format::X8_D24_Unorm_Pack32
                | Format::D32_Sfloat
                | Format::D16_Unorm_S8_Uint
                | Format::D24_Unorm_S8_Uint
                | Format::D32_Sfloat_S8_Uint
        )
    }

    /// Returns true if the format can be used as a stencil attachment.
    pub(crate) fn is_stencil_format(&self) -> bool {
        matches!(
            self,
            Format::S8_Uint
                | Format::D16_Unorm_S8_Uint
                | Format::D24_Unorm_S8_Uint
                | Format::D32_Sfloat_S8_Uint
        )
    }
}
