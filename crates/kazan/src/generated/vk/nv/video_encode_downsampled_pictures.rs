//! <https://registry.khronos.org/vulkan/specs/latest/man/html/VK_NV_video_encode_downsampled_pictures.html>
#![allow(unused_imports)]
use crate::{vk::Result as VkResult, vk::*, *};
use core::ffi::{CStr, c_char, c_int, c_void};
use core::mem::transmute;
use core::ptr;

pub const EXTENSION_NAME: &CStr = c"VK_NV_video_encode_downsampled_pictures";

pub(super) mod defs {
    #![allow(non_camel_case_types, unused_imports)]
    use crate::{vk::*, *};
    use core::ffi::{CStr, c_char, c_int, c_void};
    use core::fmt;
    use core::marker::PhantomData;
    use core::ptr;

    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/VkPhysicalDeviceVideoEncodeDownsampledPicturesFeaturesNV.html>
    #[repr(C)]
    #[derive(Copy, Clone)]
    #[must_use]
    pub struct PhysicalDeviceVideoEncodeDownsampledPicturesFeaturesNV<'a> {
        pub s_type: StructureType,
        pub p_next: *mut c_void,
        pub video_encode_downsampled_pictures: Bool32,
        pub _marker: PhantomData<&'a ()>,
    }

    #[cfg(feature = "debug")]
    impl fmt::Debug for PhysicalDeviceVideoEncodeDownsampledPicturesFeaturesNV<'_> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("PhysicalDeviceVideoEncodeDownsampledPicturesFeaturesNV")
                .field("s_type", &self.s_type)
                .field("p_next", &self.p_next)
                .field(
                    "video_encode_downsampled_pictures",
                    &self.video_encode_downsampled_pictures,
                )
                .finish()
        }
    }

    unsafe impl<'a> TaggedStructure<'a> for PhysicalDeviceVideoEncodeDownsampledPicturesFeaturesNV<'a> {
        const STRUCTURE_TYPE: StructureType =
            StructureType::PHYSICAL_DEVICE_VIDEO_ENCODE_DOWNSAMPLED_PICTURES_FEATURES_NV;
    }

    unsafe impl Extends<PhysicalDeviceFeatures2<'_>> for PhysicalDeviceVideoEncodeDownsampledPicturesFeaturesNV<'_> {}
    unsafe impl Extends<DeviceCreateInfo<'_>> for PhysicalDeviceVideoEncodeDownsampledPicturesFeaturesNV<'_> {}

    impl Default for PhysicalDeviceVideoEncodeDownsampledPicturesFeaturesNV<'_> {
        fn default() -> Self {
            Self {
                s_type: Self::STRUCTURE_TYPE,
                p_next: ptr::null_mut(),
                video_encode_downsampled_pictures: Default::default(),
                _marker: PhantomData,
            }
        }
    }

    impl<'a> PhysicalDeviceVideoEncodeDownsampledPicturesFeaturesNV<'a> {
        #[inline]
        pub fn video_encode_downsampled_pictures(mut self, video_encode_downsampled_pictures: bool) -> Self {
            self.video_encode_downsampled_pictures = video_encode_downsampled_pictures.into();
            self
        }
    }

    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/VkVideoEncodeDownsampledPicturesCapabilitiesNV.html>
    #[repr(C)]
    #[derive(Copy, Clone)]
    #[must_use]
    pub struct VideoEncodeDownsampledPicturesCapabilitiesNV<'a> {
        pub s_type: StructureType,
        pub p_next: *mut c_void,
        pub flags: VideoEncodeDownsampledPicturesCapabilityFlagsNV,
        pub supported_reference_sources: VideoEncodeDownsampledReferenceSourceFlagsNV,
        pub min_encode_input_coded_extent: Extent2D,
        pub supported_downsample_factors: VideoEncodeDownsampleFactorFlagsNV,
        pub required_components: VideoEncodeDownsampledPictureComponentFlagsNV,
        pub downsampled_picture_granularity: Extent2D,
        pub _marker: PhantomData<&'a ()>,
    }

    #[cfg(feature = "debug")]
    impl fmt::Debug for VideoEncodeDownsampledPicturesCapabilitiesNV<'_> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("VideoEncodeDownsampledPicturesCapabilitiesNV")
                .field("s_type", &self.s_type)
                .field("p_next", &self.p_next)
                .field("flags", &self.flags)
                .field("supported_reference_sources", &self.supported_reference_sources)
                .field("min_encode_input_coded_extent", &self.min_encode_input_coded_extent)
                .field("supported_downsample_factors", &self.supported_downsample_factors)
                .field("required_components", &self.required_components)
                .field("downsampled_picture_granularity", &self.downsampled_picture_granularity)
                .finish()
        }
    }

    unsafe impl<'a> TaggedStructure<'a> for VideoEncodeDownsampledPicturesCapabilitiesNV<'a> {
        const STRUCTURE_TYPE: StructureType = StructureType::VIDEO_ENCODE_DOWNSAMPLED_PICTURES_CAPABILITIES_NV;
    }

    unsafe impl Extends<VideoCapabilitiesKHR<'_>> for VideoEncodeDownsampledPicturesCapabilitiesNV<'_> {}

    impl Default for VideoEncodeDownsampledPicturesCapabilitiesNV<'_> {
        fn default() -> Self {
            Self {
                s_type: Self::STRUCTURE_TYPE,
                p_next: ptr::null_mut(),
                flags: Default::default(),
                supported_reference_sources: Default::default(),
                min_encode_input_coded_extent: Default::default(),
                supported_downsample_factors: Default::default(),
                required_components: Default::default(),
                downsampled_picture_granularity: Default::default(),
                _marker: PhantomData,
            }
        }
    }

    impl<'a> VideoEncodeDownsampledPicturesCapabilitiesNV<'a> {
        #[inline]
        pub fn flags(mut self, flags: VideoEncodeDownsampledPicturesCapabilityFlagsNV) -> Self {
            self.flags = flags;
            self
        }

        #[inline]
        pub fn supported_reference_sources(
            mut self,
            supported_reference_sources: VideoEncodeDownsampledReferenceSourceFlagsNV,
        ) -> Self {
            self.supported_reference_sources = supported_reference_sources;
            self
        }

        #[inline]
        pub fn min_encode_input_coded_extent(mut self, min_encode_input_coded_extent: Extent2D) -> Self {
            self.min_encode_input_coded_extent = min_encode_input_coded_extent;
            self
        }

        #[inline]
        pub fn supported_downsample_factors(
            mut self,
            supported_downsample_factors: VideoEncodeDownsampleFactorFlagsNV,
        ) -> Self {
            self.supported_downsample_factors = supported_downsample_factors;
            self
        }

        #[inline]
        pub fn required_components(
            mut self,
            required_components: VideoEncodeDownsampledPictureComponentFlagsNV,
        ) -> Self {
            self.required_components = required_components;
            self
        }

        #[inline]
        pub fn downsampled_picture_granularity(mut self, downsampled_picture_granularity: Extent2D) -> Self {
            self.downsampled_picture_granularity = downsampled_picture_granularity;
            self
        }
    }

    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/VkVideoEncodeQualityLevelDownsampledPicturesPropertiesNV.html>
    #[repr(C)]
    #[derive(Copy, Clone)]
    #[must_use]
    pub struct VideoEncodeQualityLevelDownsampledPicturesPropertiesNV<'a> {
        pub s_type: StructureType,
        pub p_next: *mut c_void,
        pub prefers_downsampled_pictures: Bool32,
        pub preferred_reference_source: VideoEncodeDownsampledReferenceSourceFlagBitsNV,
        pub used_downsample_factors: VideoEncodeDownsampleFactorFlagsNV,
        pub _marker: PhantomData<&'a ()>,
    }

    #[cfg(feature = "debug")]
    impl fmt::Debug for VideoEncodeQualityLevelDownsampledPicturesPropertiesNV<'_> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("VideoEncodeQualityLevelDownsampledPicturesPropertiesNV")
                .field("s_type", &self.s_type)
                .field("p_next", &self.p_next)
                .field("prefers_downsampled_pictures", &self.prefers_downsampled_pictures)
                .field("preferred_reference_source", &self.preferred_reference_source)
                .field("used_downsample_factors", &self.used_downsample_factors)
                .finish()
        }
    }

    unsafe impl<'a> TaggedStructure<'a> for VideoEncodeQualityLevelDownsampledPicturesPropertiesNV<'a> {
        const STRUCTURE_TYPE: StructureType =
            StructureType::VIDEO_ENCODE_QUALITY_LEVEL_DOWNSAMPLED_PICTURES_PROPERTIES_NV;
    }

    unsafe impl Extends<VideoEncodeQualityLevelPropertiesKHR<'_>>
        for VideoEncodeQualityLevelDownsampledPicturesPropertiesNV<'_>
    {
    }

    impl Default for VideoEncodeQualityLevelDownsampledPicturesPropertiesNV<'_> {
        fn default() -> Self {
            Self {
                s_type: Self::STRUCTURE_TYPE,
                p_next: ptr::null_mut(),
                prefers_downsampled_pictures: Default::default(),
                preferred_reference_source: Default::default(),
                used_downsample_factors: Default::default(),
                _marker: PhantomData,
            }
        }
    }

    impl<'a> VideoEncodeQualityLevelDownsampledPicturesPropertiesNV<'a> {
        #[inline]
        pub fn prefers_downsampled_pictures(mut self, prefers_downsampled_pictures: bool) -> Self {
            self.prefers_downsampled_pictures = prefers_downsampled_pictures.into();
            self
        }

        #[inline]
        pub fn preferred_reference_source(
            mut self,
            preferred_reference_source: VideoEncodeDownsampledReferenceSourceFlagBitsNV,
        ) -> Self {
            self.preferred_reference_source = preferred_reference_source;
            self
        }

        #[inline]
        pub fn used_downsample_factors(mut self, used_downsample_factors: VideoEncodeDownsampleFactorFlagsNV) -> Self {
            self.used_downsample_factors = used_downsample_factors;
            self
        }
    }

    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/VkVideoEncodeDownsampledPicturesInfoNV.html>
    #[repr(C)]
    #[derive(Copy, Clone)]
    #[must_use]
    pub struct VideoEncodeDownsampledPicturesInfoNV<'a> {
        pub s_type: StructureType,
        pub p_next: *const c_void,
        pub downsample_factors: VideoEncodeDownsampleFactorFlagsNV,
        pub downsampled_input_picture_count: u32,
        pub p_downsampled_input_pictures: *const VideoPictureResourceInfoKHR<'a>,
        pub filter_class: VideoEncodeDownsamplingFilterClassNV,
        pub reference_source: VideoEncodeDownsampledReferenceSourceFlagBitsNV,
        pub components: VideoEncodeDownsampledPictureComponentFlagsNV,
        pub _marker: PhantomData<&'a ()>,
    }

    #[cfg(feature = "debug")]
    impl fmt::Debug for VideoEncodeDownsampledPicturesInfoNV<'_> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("VideoEncodeDownsampledPicturesInfoNV")
                .field("s_type", &self.s_type)
                .field("p_next", &self.p_next)
                .field("downsample_factors", &self.downsample_factors)
                .field("downsampled_input_picture_count", &self.downsampled_input_picture_count)
                .field("p_downsampled_input_pictures", &self.p_downsampled_input_pictures)
                .field("filter_class", &self.filter_class)
                .field("reference_source", &self.reference_source)
                .field("components", &self.components)
                .finish()
        }
    }

    unsafe impl<'a> TaggedStructure<'a> for VideoEncodeDownsampledPicturesInfoNV<'a> {
        const STRUCTURE_TYPE: StructureType = StructureType::VIDEO_ENCODE_DOWNSAMPLED_PICTURES_INFO_NV;
    }

    unsafe impl Extends<VideoEncodeInfoKHR<'_>> for VideoEncodeDownsampledPicturesInfoNV<'_> {}

    impl Default for VideoEncodeDownsampledPicturesInfoNV<'_> {
        fn default() -> Self {
            Self {
                s_type: Self::STRUCTURE_TYPE,
                p_next: ptr::null(),
                downsample_factors: Default::default(),
                downsampled_input_picture_count: Default::default(),
                p_downsampled_input_pictures: ptr::null(),
                filter_class: Default::default(),
                reference_source: Default::default(),
                components: Default::default(),
                _marker: PhantomData,
            }
        }
    }

    impl<'a> VideoEncodeDownsampledPicturesInfoNV<'a> {
        #[inline]
        pub fn downsample_factors(mut self, downsample_factors: VideoEncodeDownsampleFactorFlagsNV) -> Self {
            self.downsample_factors = downsample_factors;
            self
        }

        #[inline]
        pub fn downsampled_input_pictures(
            mut self,
            downsampled_input_pictures: &'a [VideoPictureResourceInfoKHR<'_>],
        ) -> Self {
            self.downsampled_input_picture_count = downsampled_input_pictures.len().try_into().unwrap();
            self.p_downsampled_input_pictures = downsampled_input_pictures.as_ptr() as _;
            self
        }

        #[inline]
        pub fn filter_class(mut self, filter_class: VideoEncodeDownsamplingFilterClassNV) -> Self {
            self.filter_class = filter_class;
            self
        }

        #[inline]
        pub fn reference_source(mut self, reference_source: VideoEncodeDownsampledReferenceSourceFlagBitsNV) -> Self {
            self.reference_source = reference_source;
            self
        }

        #[inline]
        pub fn components(mut self, components: VideoEncodeDownsampledPictureComponentFlagsNV) -> Self {
            self.components = components;
            self
        }
    }

    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/VkVideoEncodeDownsampledPicturesSessionCreateInfoNV.html>
    #[repr(C)]
    #[derive(Copy, Clone)]
    #[must_use]
    pub struct VideoEncodeDownsampledPicturesSessionCreateInfoNV<'a> {
        pub s_type: StructureType,
        pub p_next: *const c_void,
        pub downsample_factors: VideoEncodeDownsampleFactorFlagsNV,
        pub _marker: PhantomData<&'a ()>,
    }

    #[cfg(feature = "debug")]
    impl fmt::Debug for VideoEncodeDownsampledPicturesSessionCreateInfoNV<'_> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("VideoEncodeDownsampledPicturesSessionCreateInfoNV")
                .field("s_type", &self.s_type)
                .field("p_next", &self.p_next)
                .field("downsample_factors", &self.downsample_factors)
                .finish()
        }
    }

    unsafe impl<'a> TaggedStructure<'a> for VideoEncodeDownsampledPicturesSessionCreateInfoNV<'a> {
        const STRUCTURE_TYPE: StructureType = StructureType::VIDEO_ENCODE_DOWNSAMPLED_PICTURES_SESSION_CREATE_INFO_NV;
    }

    unsafe impl Extends<VideoSessionCreateInfoKHR<'_>> for VideoEncodeDownsampledPicturesSessionCreateInfoNV<'_> {}

    impl Default for VideoEncodeDownsampledPicturesSessionCreateInfoNV<'_> {
        fn default() -> Self {
            Self {
                s_type: Self::STRUCTURE_TYPE,
                p_next: ptr::null(),
                downsample_factors: Default::default(),
                _marker: PhantomData,
            }
        }
    }

    impl<'a> VideoEncodeDownsampledPicturesSessionCreateInfoNV<'a> {
        #[inline]
        pub fn downsample_factors(mut self, downsample_factors: VideoEncodeDownsampleFactorFlagsNV) -> Self {
            self.downsample_factors = downsample_factors;
            self
        }
    }

    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/VkVideoEncodeDownsampledPictureImageCreateInfoNV.html>
    #[repr(C)]
    #[derive(Copy, Clone)]
    #[must_use]
    pub struct VideoEncodeDownsampledPictureImageCreateInfoNV<'a> {
        pub s_type: StructureType,
        pub p_next: *const c_void,
        pub downsample_factors: VideoEncodeDownsampleFactorFlagsNV,
        pub _marker: PhantomData<&'a ()>,
    }

    #[cfg(feature = "debug")]
    impl fmt::Debug for VideoEncodeDownsampledPictureImageCreateInfoNV<'_> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("VideoEncodeDownsampledPictureImageCreateInfoNV")
                .field("s_type", &self.s_type)
                .field("p_next", &self.p_next)
                .field("downsample_factors", &self.downsample_factors)
                .finish()
        }
    }

    unsafe impl<'a> TaggedStructure<'a> for VideoEncodeDownsampledPictureImageCreateInfoNV<'a> {
        const STRUCTURE_TYPE: StructureType = StructureType::VIDEO_ENCODE_DOWNSAMPLED_PICTURE_IMAGE_CREATE_INFO_NV;
    }

    unsafe impl Extends<ImageCreateInfo<'_>> for VideoEncodeDownsampledPictureImageCreateInfoNV<'_> {}
    unsafe impl Extends<PhysicalDeviceImageFormatInfo2<'_>> for VideoEncodeDownsampledPictureImageCreateInfoNV<'_> {}

    impl Default for VideoEncodeDownsampledPictureImageCreateInfoNV<'_> {
        fn default() -> Self {
            Self {
                s_type: Self::STRUCTURE_TYPE,
                p_next: ptr::null(),
                downsample_factors: Default::default(),
                _marker: PhantomData,
            }
        }
    }

    impl<'a> VideoEncodeDownsampledPictureImageCreateInfoNV<'a> {
        #[inline]
        pub fn downsample_factors(mut self, downsample_factors: VideoEncodeDownsampleFactorFlagsNV) -> Self {
            self.downsample_factors = downsample_factors;
            self
        }
    }

    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/VkVideoEncodeDownsamplingFilterClassNV.html>
    #[repr(transparent)]
    #[derive(Copy, Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct VideoEncodeDownsamplingFilterClassNV(i32);

    impl VideoEncodeDownsamplingFilterClassNV {
        #[inline]
        pub const fn from_raw(x: i32) -> Self {
            Self(x)
        }
        #[inline]
        pub const fn as_raw(self) -> i32 {
            self.0
        }

        pub const LOW_PASS_NV: Self = Self(0);
        pub const POINT_SAMPLED_NV: Self = Self(1);
    }

    impl fmt::Debug for VideoEncodeDownsamplingFilterClassNV {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            let name = match *self {
                Self::LOW_PASS_NV => Some("LOW_PASS_NV"),
                Self::POINT_SAMPLED_NV => Some("POINT_SAMPLED_NV"),
                _ => None,
            };
            if let Some(name) = name {
                f.write_str(name)
            } else {
                self.0.fmt(f)
            }
        }
    }

    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/VkVideoEncodeDownsampledPicturesCapabilityFlagsNV.html>
    #[repr(transparent)]
    #[derive(Copy, Clone, PartialEq, Eq, Hash)]
    pub struct VideoEncodeDownsampledPicturesCapabilityFlagsNV(Flags);
    vk_bitflags_wrapped!(
        VideoEncodeDownsampledPicturesCapabilityFlagsNV,
        Flags,
        VideoEncodeDownsampledPicturesCapabilityFlagBitsNV
    );

    impl fmt::Debug for VideoEncodeDownsampledPicturesCapabilityFlagsNV {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            const KNOWN: &[(Flags, &str)] = &[
                (
                    VideoEncodeDownsampledPicturesCapabilityFlagBitsNV::DOWNSAMPLED_INPUT_NV.0,
                    "DOWNSAMPLED_INPUT_NV",
                ),
                (
                    VideoEncodeDownsampledPicturesCapabilityFlagBitsNV::IMPLEMENTATION_DOWNSAMPLING_NV.0,
                    "IMPLEMENTATION_DOWNSAMPLING_NV",
                ),
                (
                    VideoEncodeDownsampledPicturesCapabilityFlagBitsNV::ENCODE_INPUT_MARGIN_READ_NV.0,
                    "ENCODE_INPUT_MARGIN_READ_NV",
                ),
                (
                    VideoEncodeDownsampledPicturesCapabilityFlagBitsNV::DOWNSAMPLED_MARGIN_READ_NV.0,
                    "DOWNSAMPLED_MARGIN_READ_NV",
                ),
            ];
            debug_flags(f, KNOWN, self.0)
        }
    }

    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/VkVideoEncodeDownsampledPicturesCapabilityFlagBitsNV.html>
    #[repr(transparent)]
    #[derive(Copy, Clone, Default, PartialEq, Eq, Hash)]
    pub struct VideoEncodeDownsampledPicturesCapabilityFlagBitsNV(u32);

    impl VideoEncodeDownsampledPicturesCapabilityFlagBitsNV {
        pub const DOWNSAMPLED_INPUT_NV: Self = Self(1 << 0);
        pub const IMPLEMENTATION_DOWNSAMPLING_NV: Self = Self(1 << 1);
        pub const ENCODE_INPUT_MARGIN_READ_NV: Self = Self(1 << 2);
        pub const DOWNSAMPLED_MARGIN_READ_NV: Self = Self(1 << 3);
    }

    impl fmt::Debug for VideoEncodeDownsampledPicturesCapabilityFlagBitsNV {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            let name = match *self {
                Self::DOWNSAMPLED_INPUT_NV => Some("DOWNSAMPLED_INPUT_NV"),
                Self::IMPLEMENTATION_DOWNSAMPLING_NV => Some("IMPLEMENTATION_DOWNSAMPLING_NV"),
                Self::ENCODE_INPUT_MARGIN_READ_NV => Some("ENCODE_INPUT_MARGIN_READ_NV"),
                Self::DOWNSAMPLED_MARGIN_READ_NV => Some("DOWNSAMPLED_MARGIN_READ_NV"),
                _ => None,
            };
            if let Some(name) = name {
                f.write_str(name)
            } else {
                self.0.fmt(f)
            }
        }
    }

    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/VkVideoEncodeDownsampledReferenceSourceFlagsNV.html>
    #[repr(transparent)]
    #[derive(Copy, Clone, PartialEq, Eq, Hash)]
    pub struct VideoEncodeDownsampledReferenceSourceFlagsNV(Flags);
    vk_bitflags_wrapped!(
        VideoEncodeDownsampledReferenceSourceFlagsNV,
        Flags,
        VideoEncodeDownsampledReferenceSourceFlagBitsNV
    );

    impl VideoEncodeDownsampledReferenceSourceFlagsNV {
        pub const NONE: Self = Self(0);
    }

    impl fmt::Debug for VideoEncodeDownsampledReferenceSourceFlagsNV {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            const KNOWN: &[(Flags, &str)] = &[(
                VideoEncodeDownsampledReferenceSourceFlagBitsNV::IMPLEMENTATION_NV.0,
                "IMPLEMENTATION_NV",
            )];
            debug_flags(f, KNOWN, self.0)
        }
    }

    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/VkVideoEncodeDownsampledReferenceSourceFlagBitsNV.html>
    #[repr(transparent)]
    #[derive(Copy, Clone, Default, PartialEq, Eq, Hash)]
    pub struct VideoEncodeDownsampledReferenceSourceFlagBitsNV(u32);

    impl VideoEncodeDownsampledReferenceSourceFlagBitsNV {
        pub const IMPLEMENTATION_NV: Self = Self(1 << 2);
    }

    impl fmt::Debug for VideoEncodeDownsampledReferenceSourceFlagBitsNV {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            let name = match *self {
                Self::IMPLEMENTATION_NV => Some("IMPLEMENTATION_NV"),
                _ => None,
            };
            if let Some(name) = name {
                f.write_str(name)
            } else {
                self.0.fmt(f)
            }
        }
    }

    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/VkVideoEncodeDownsampleFactorFlagsNV.html>
    #[repr(transparent)]
    #[derive(Copy, Clone, PartialEq, Eq, Hash)]
    pub struct VideoEncodeDownsampleFactorFlagsNV(Flags);
    vk_bitflags_wrapped!(
        VideoEncodeDownsampleFactorFlagsNV,
        Flags,
        VideoEncodeDownsampleFactorFlagBitsNV
    );

    impl fmt::Debug for VideoEncodeDownsampleFactorFlagsNV {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            const KNOWN: &[(Flags, &str)] = &[
                (VideoEncodeDownsampleFactorFlagBitsNV::_2X2_NV.0, "_2X2_NV"),
                (VideoEncodeDownsampleFactorFlagBitsNV::_4X4_NV.0, "_4X4_NV"),
                (VideoEncodeDownsampleFactorFlagBitsNV::_8X8_NV.0, "_8X8_NV"),
                (VideoEncodeDownsampleFactorFlagBitsNV::_16X16_NV.0, "_16X16_NV"),
            ];
            debug_flags(f, KNOWN, self.0)
        }
    }

    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/VkVideoEncodeDownsampleFactorFlagBitsNV.html>
    #[repr(transparent)]
    #[derive(Copy, Clone, Default, PartialEq, Eq, Hash)]
    pub struct VideoEncodeDownsampleFactorFlagBitsNV(u32);

    impl VideoEncodeDownsampleFactorFlagBitsNV {
        pub const _2X2_NV: Self = Self(1 << 0);
        pub const _4X4_NV: Self = Self(1 << 1);
        pub const _8X8_NV: Self = Self(1 << 2);
        pub const _16X16_NV: Self = Self(1 << 3);
    }

    impl fmt::Debug for VideoEncodeDownsampleFactorFlagBitsNV {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            let name = match *self {
                Self::_2X2_NV => Some("_2X2_NV"),
                Self::_4X4_NV => Some("_4X4_NV"),
                Self::_8X8_NV => Some("_8X8_NV"),
                Self::_16X16_NV => Some("_16X16_NV"),
                _ => None,
            };
            if let Some(name) = name {
                f.write_str(name)
            } else {
                self.0.fmt(f)
            }
        }
    }

    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/VkVideoEncodeDownsampledPictureComponentFlagsNV.html>
    #[repr(transparent)]
    #[derive(Copy, Clone, PartialEq, Eq, Hash)]
    pub struct VideoEncodeDownsampledPictureComponentFlagsNV(Flags);
    vk_bitflags_wrapped!(
        VideoEncodeDownsampledPictureComponentFlagsNV,
        Flags,
        VideoEncodeDownsampledPictureComponentFlagBitsNV
    );

    impl fmt::Debug for VideoEncodeDownsampledPictureComponentFlagsNV {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            const KNOWN: &[(Flags, &str)] = &[
                (VideoEncodeDownsampledPictureComponentFlagBitsNV::LUMA_NV.0, "LUMA_NV"),
                (
                    VideoEncodeDownsampledPictureComponentFlagBitsNV::CHROMA_NV.0,
                    "CHROMA_NV",
                ),
            ];
            debug_flags(f, KNOWN, self.0)
        }
    }

    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/VkVideoEncodeDownsampledPictureComponentFlagBitsNV.html>
    #[repr(transparent)]
    #[derive(Copy, Clone, Default, PartialEq, Eq, Hash)]
    pub struct VideoEncodeDownsampledPictureComponentFlagBitsNV(u32);

    impl VideoEncodeDownsampledPictureComponentFlagBitsNV {
        pub const LUMA_NV: Self = Self(1 << 0);
        pub const CHROMA_NV: Self = Self(1 << 1);
    }

    impl fmt::Debug for VideoEncodeDownsampledPictureComponentFlagBitsNV {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            let name = match *self {
                Self::LUMA_NV => Some("LUMA_NV"),
                Self::CHROMA_NV => Some("CHROMA_NV"),
                _ => None,
            };
            if let Some(name) = name {
                f.write_str(name)
            } else {
                self.0.fmt(f)
            }
        }
    }
}

#[cfg(feature = "ffi")]
pub(super) mod ffi {
    #![allow(non_camel_case_types)]
    use super::defs::*;

    pub type VkPhysicalDeviceVideoEncodeDownsampledPicturesFeaturesNV =
        PhysicalDeviceVideoEncodeDownsampledPicturesFeaturesNV<'static>;
    pub type VkVideoEncodeDownsampledPicturesCapabilitiesNV = VideoEncodeDownsampledPicturesCapabilitiesNV<'static>;
    pub type VkVideoEncodeQualityLevelDownsampledPicturesPropertiesNV =
        VideoEncodeQualityLevelDownsampledPicturesPropertiesNV<'static>;
    pub type VkVideoEncodeDownsampledPicturesInfoNV = VideoEncodeDownsampledPicturesInfoNV<'static>;
    pub type VkVideoEncodeDownsampledPicturesSessionCreateInfoNV =
        VideoEncodeDownsampledPicturesSessionCreateInfoNV<'static>;
    pub type VkVideoEncodeDownsampledPictureImageCreateInfoNV = VideoEncodeDownsampledPictureImageCreateInfoNV<'static>;
    pub type VkVideoEncodeDownsamplingFilterClassNV = VideoEncodeDownsamplingFilterClassNV;
    pub type VkVideoEncodeDownsampledPicturesCapabilityFlagsNV = VideoEncodeDownsampledPicturesCapabilityFlagsNV;
    pub type VkVideoEncodeDownsampledPicturesCapabilityFlagBitsNV = VideoEncodeDownsampledPicturesCapabilityFlagBitsNV;
    pub type VkVideoEncodeDownsampledReferenceSourceFlagsNV = VideoEncodeDownsampledReferenceSourceFlagsNV;
    pub type VkVideoEncodeDownsampledReferenceSourceFlagBitsNV = VideoEncodeDownsampledReferenceSourceFlagBitsNV;
    pub type VkVideoEncodeDownsampleFactorFlagsNV = VideoEncodeDownsampleFactorFlagsNV;
    pub type VkVideoEncodeDownsampleFactorFlagBitsNV = VideoEncodeDownsampleFactorFlagBitsNV;
    pub type VkVideoEncodeDownsampledPictureComponentFlagsNV = VideoEncodeDownsampledPictureComponentFlagsNV;
    pub type VkVideoEncodeDownsampledPictureComponentFlagBitsNV = VideoEncodeDownsampledPictureComponentFlagBitsNV;
    impl PhysicalDeviceVideoEncodeDownsampledPicturesFeaturesNV<'_> {
        #[inline]
        pub unsafe fn drop_lifetime_for_ffi(&self) -> &VkPhysicalDeviceVideoEncodeDownsampledPicturesFeaturesNV {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl VideoEncodeDownsampledPicturesCapabilitiesNV<'_> {
        #[inline]
        pub unsafe fn drop_lifetime_for_ffi(&self) -> &VkVideoEncodeDownsampledPicturesCapabilitiesNV {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl VideoEncodeQualityLevelDownsampledPicturesPropertiesNV<'_> {
        #[inline]
        pub unsafe fn drop_lifetime_for_ffi(&self) -> &VkVideoEncodeQualityLevelDownsampledPicturesPropertiesNV {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl VideoEncodeDownsampledPicturesInfoNV<'_> {
        #[inline]
        pub unsafe fn drop_lifetime_for_ffi(&self) -> &VkVideoEncodeDownsampledPicturesInfoNV {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl VideoEncodeDownsampledPicturesSessionCreateInfoNV<'_> {
        #[inline]
        pub unsafe fn drop_lifetime_for_ffi(&self) -> &VkVideoEncodeDownsampledPicturesSessionCreateInfoNV {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl VideoEncodeDownsampledPictureImageCreateInfoNV<'_> {
        #[inline]
        pub unsafe fn drop_lifetime_for_ffi(&self) -> &VkVideoEncodeDownsampledPictureImageCreateInfoNV {
            unsafe { core::mem::transmute(self) }
        }
    }
}
