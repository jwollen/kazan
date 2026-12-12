//! <https://registry.khronos.org/vulkan/specs/latest/man/html/VK_NV_video_encode_rate_limited_quantization_map.html>
#![allow(unused_imports)]
use crate::{vk::Result as VkResult, vk::*, *};
use core::ffi::{CStr, c_char, c_int, c_void};
use core::mem::transmute;
use core::ptr;

pub const EXTENSION_NAME: &CStr = c"VK_NV_video_encode_rate_limited_quantization_map";

pub(super) mod defs {
    #![allow(non_camel_case_types, unused_imports)]
    use crate::{vk::*, *};
    use core::ffi::{CStr, c_char, c_int, c_void};
    use core::fmt;
    use core::marker::PhantomData;
    use core::ptr;

    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/VkPhysicalDeviceVideoEncodeRateLimitedQuantizationMapFeaturesNV.html>
    #[repr(C)]
    #[derive(Copy, Clone)]
    #[must_use]
    pub struct PhysicalDeviceVideoEncodeRateLimitedQuantizationMapFeaturesNV<'a> {
        pub s_type: StructureType,
        pub p_next: *mut c_void,
        pub video_encode_rate_limited_quantization_map: Bool32,
        pub _marker: PhantomData<&'a ()>,
    }

    #[cfg(feature = "debug")]
    impl fmt::Debug for PhysicalDeviceVideoEncodeRateLimitedQuantizationMapFeaturesNV<'_> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("PhysicalDeviceVideoEncodeRateLimitedQuantizationMapFeaturesNV")
                .field("s_type", &self.s_type)
                .field("p_next", &self.p_next)
                .field(
                    "video_encode_rate_limited_quantization_map",
                    &self.video_encode_rate_limited_quantization_map,
                )
                .finish()
        }
    }

    unsafe impl<'a> TaggedStructure<'a> for PhysicalDeviceVideoEncodeRateLimitedQuantizationMapFeaturesNV<'a> {
        const STRUCTURE_TYPE: StructureType =
            StructureType::PHYSICAL_DEVICE_VIDEO_ENCODE_RATE_LIMITED_QUANTIZATION_MAP_FEATURES_NV;
    }

    unsafe impl Extends<PhysicalDeviceFeatures2<'_>> for PhysicalDeviceVideoEncodeRateLimitedQuantizationMapFeaturesNV<'_> {}
    unsafe impl Extends<DeviceCreateInfo<'_>> for PhysicalDeviceVideoEncodeRateLimitedQuantizationMapFeaturesNV<'_> {}

    impl Default for PhysicalDeviceVideoEncodeRateLimitedQuantizationMapFeaturesNV<'_> {
        fn default() -> Self {
            Self {
                s_type: Self::STRUCTURE_TYPE,
                p_next: ptr::null_mut(),
                video_encode_rate_limited_quantization_map: Default::default(),
                _marker: PhantomData,
            }
        }
    }

    impl<'a> PhysicalDeviceVideoEncodeRateLimitedQuantizationMapFeaturesNV<'a> {
        #[inline]
        pub fn video_encode_rate_limited_quantization_map(
            mut self,
            video_encode_rate_limited_quantization_map: bool,
        ) -> Self {
            self.video_encode_rate_limited_quantization_map = video_encode_rate_limited_quantization_map.into();
            self
        }
    }

    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/VkVideoEncodeRateLimitedQuantizationMapCapabilitiesNV.html>
    #[repr(C)]
    #[derive(Copy, Clone)]
    #[must_use]
    pub struct VideoEncodeRateLimitedQuantizationMapCapabilitiesNV<'a> {
        pub s_type: StructureType,
        pub p_next: *mut c_void,
        pub rate_limited_delta_flags: VideoEncodeRateLimitedQuantizationMapFlagsNV,
        pub _marker: PhantomData<&'a ()>,
    }

    #[cfg(feature = "debug")]
    impl fmt::Debug for VideoEncodeRateLimitedQuantizationMapCapabilitiesNV<'_> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("VideoEncodeRateLimitedQuantizationMapCapabilitiesNV")
                .field("s_type", &self.s_type)
                .field("p_next", &self.p_next)
                .field("rate_limited_delta_flags", &self.rate_limited_delta_flags)
                .finish()
        }
    }

    unsafe impl<'a> TaggedStructure<'a> for VideoEncodeRateLimitedQuantizationMapCapabilitiesNV<'a> {
        const STRUCTURE_TYPE: StructureType = StructureType::VIDEO_ENCODE_RATE_LIMITED_QUANTIZATION_MAP_CAPABILITIES_NV;
    }

    unsafe impl Extends<VideoCapabilitiesKHR<'_>> for VideoEncodeRateLimitedQuantizationMapCapabilitiesNV<'_> {}

    impl Default for VideoEncodeRateLimitedQuantizationMapCapabilitiesNV<'_> {
        fn default() -> Self {
            Self {
                s_type: Self::STRUCTURE_TYPE,
                p_next: ptr::null_mut(),
                rate_limited_delta_flags: Default::default(),
                _marker: PhantomData,
            }
        }
    }

    impl<'a> VideoEncodeRateLimitedQuantizationMapCapabilitiesNV<'a> {
        #[inline]
        pub fn rate_limited_delta_flags(
            mut self,
            rate_limited_delta_flags: VideoEncodeRateLimitedQuantizationMapFlagsNV,
        ) -> Self {
            self.rate_limited_delta_flags = rate_limited_delta_flags;
            self
        }
    }

    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/VkVideoEncodeRateLimitedQuantizationMapInfoNV.html>
    #[repr(C)]
    #[derive(Copy, Clone)]
    #[must_use]
    pub struct VideoEncodeRateLimitedQuantizationMapInfoNV<'a> {
        pub s_type: StructureType,
        pub p_next: *const c_void,
        pub rate_limited: Bool32,
        pub _marker: PhantomData<&'a ()>,
    }

    #[cfg(feature = "debug")]
    impl fmt::Debug for VideoEncodeRateLimitedQuantizationMapInfoNV<'_> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("VideoEncodeRateLimitedQuantizationMapInfoNV")
                .field("s_type", &self.s_type)
                .field("p_next", &self.p_next)
                .field("rate_limited", &self.rate_limited)
                .finish()
        }
    }

    unsafe impl<'a> TaggedStructure<'a> for VideoEncodeRateLimitedQuantizationMapInfoNV<'a> {
        const STRUCTURE_TYPE: StructureType = StructureType::VIDEO_ENCODE_RATE_LIMITED_QUANTIZATION_MAP_INFO_NV;
    }

    unsafe impl Extends<VideoEncodeInfoKHR<'_>> for VideoEncodeRateLimitedQuantizationMapInfoNV<'_> {}

    impl Default for VideoEncodeRateLimitedQuantizationMapInfoNV<'_> {
        fn default() -> Self {
            Self {
                s_type: Self::STRUCTURE_TYPE,
                p_next: ptr::null(),
                rate_limited: Default::default(),
                _marker: PhantomData,
            }
        }
    }

    impl<'a> VideoEncodeRateLimitedQuantizationMapInfoNV<'a> {
        #[inline]
        pub fn rate_limited(mut self, rate_limited: bool) -> Self {
            self.rate_limited = rate_limited.into();
            self
        }
    }

    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/VkVideoEncodeRateLimitedQuantizationMapFlagsNV.html>
    #[repr(transparent)]
    #[derive(Copy, Clone, PartialEq, Eq, Hash)]
    pub struct VideoEncodeRateLimitedQuantizationMapFlagsNV(Flags);
    vk_bitflags_wrapped!(
        VideoEncodeRateLimitedQuantizationMapFlagsNV,
        Flags,
        VideoEncodeRateLimitedQuantizationMapFlagBitsNV
    );

    impl fmt::Debug for VideoEncodeRateLimitedQuantizationMapFlagsNV {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            const KNOWN: &[(Flags, &str)] = &[
                (
                    VideoEncodeRateLimitedQuantizationMapFlagBitsNV::LIMIT_NEGATIVE_DELTAS_NV.0,
                    "LIMIT_NEGATIVE_DELTAS_NV",
                ),
                (
                    VideoEncodeRateLimitedQuantizationMapFlagBitsNV::LIMIT_POSITIVE_DELTAS_NV.0,
                    "LIMIT_POSITIVE_DELTAS_NV",
                ),
            ];
            debug_flags(f, KNOWN, self.0)
        }
    }

    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/VkVideoEncodeRateLimitedQuantizationMapFlagBitsNV.html>
    #[repr(transparent)]
    #[derive(Copy, Clone, Default, PartialEq, Eq, Hash)]
    pub struct VideoEncodeRateLimitedQuantizationMapFlagBitsNV(u32);

    impl VideoEncodeRateLimitedQuantizationMapFlagBitsNV {
        pub const LIMIT_NEGATIVE_DELTAS_NV: Self = Self(1 << 0);
        pub const LIMIT_POSITIVE_DELTAS_NV: Self = Self(1 << 1);
    }

    impl fmt::Debug for VideoEncodeRateLimitedQuantizationMapFlagBitsNV {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            let name = match *self {
                Self::LIMIT_NEGATIVE_DELTAS_NV => Some("LIMIT_NEGATIVE_DELTAS_NV"),
                Self::LIMIT_POSITIVE_DELTAS_NV => Some("LIMIT_POSITIVE_DELTAS_NV"),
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

    pub type VkPhysicalDeviceVideoEncodeRateLimitedQuantizationMapFeaturesNV =
        PhysicalDeviceVideoEncodeRateLimitedQuantizationMapFeaturesNV<'static>;
    pub type VkVideoEncodeRateLimitedQuantizationMapCapabilitiesNV =
        VideoEncodeRateLimitedQuantizationMapCapabilitiesNV<'static>;
    pub type VkVideoEncodeRateLimitedQuantizationMapInfoNV = VideoEncodeRateLimitedQuantizationMapInfoNV<'static>;
    pub type VkVideoEncodeRateLimitedQuantizationMapFlagsNV = VideoEncodeRateLimitedQuantizationMapFlagsNV;
    pub type VkVideoEncodeRateLimitedQuantizationMapFlagBitsNV = VideoEncodeRateLimitedQuantizationMapFlagBitsNV;
    impl PhysicalDeviceVideoEncodeRateLimitedQuantizationMapFeaturesNV<'_> {
        #[inline]
        pub unsafe fn drop_lifetime_for_ffi(&self) -> &VkPhysicalDeviceVideoEncodeRateLimitedQuantizationMapFeaturesNV {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl VideoEncodeRateLimitedQuantizationMapCapabilitiesNV<'_> {
        #[inline]
        pub unsafe fn drop_lifetime_for_ffi(&self) -> &VkVideoEncodeRateLimitedQuantizationMapCapabilitiesNV {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl VideoEncodeRateLimitedQuantizationMapInfoNV<'_> {
        #[inline]
        pub unsafe fn drop_lifetime_for_ffi(&self) -> &VkVideoEncodeRateLimitedQuantizationMapInfoNV {
            unsafe { core::mem::transmute(self) }
        }
    }
}
