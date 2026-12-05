//! <https://registry.khronos.org/vulkan/specs/latest/man/html/VK_NV_ycbcr_image_mipmaps.html>
#![allow(unused_imports)]
use crate::{vk::Result as VkResult, vk::*, *};
use core::ffi::{CStr, c_char, c_int, c_void};
use core::mem::transmute;
use core::ptr;

pub const EXTENSION_NAME: &CStr = c"VK_NV_ycbcr_image_mipmaps";

pub(super) mod defs {
    #![allow(non_camel_case_types, unused_imports)]
    use crate::{vk::*, *};
    use core::ffi::{CStr, c_char, c_int, c_void};
    use core::fmt;
    use core::marker::PhantomData;
    use core::ptr;

    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/VkPhysicalDeviceYcbcrImageMipmapsFeaturesNV.html>
    #[repr(C)]
    #[derive(Copy, Clone)]
    #[must_use]
    pub struct PhysicalDeviceYcbcrImageMipmapsFeaturesNV<'a> {
        pub s_type: StructureType,
        pub p_next: *mut c_void,
        pub ycbcr_image_mipmaps: Bool32,
        pub _marker: PhantomData<&'a ()>,
    }

    #[cfg(feature = "debug")]
    impl fmt::Debug for PhysicalDeviceYcbcrImageMipmapsFeaturesNV<'_> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("PhysicalDeviceYcbcrImageMipmapsFeaturesNV")
                .field("s_type", &self.s_type)
                .field("p_next", &self.p_next)
                .field("ycbcr_image_mipmaps", &self.ycbcr_image_mipmaps)
                .finish()
        }
    }

    unsafe impl<'a> TaggedStructure<'a> for PhysicalDeviceYcbcrImageMipmapsFeaturesNV<'a> {
        const STRUCTURE_TYPE: StructureType = StructureType::PHYSICAL_DEVICE_YCBCR_IMAGE_MIPMAPS_FEATURES_NV;
    }

    unsafe impl Extends<PhysicalDeviceFeatures2<'_>> for PhysicalDeviceYcbcrImageMipmapsFeaturesNV<'_> {}
    unsafe impl Extends<DeviceCreateInfo<'_>> for PhysicalDeviceYcbcrImageMipmapsFeaturesNV<'_> {}

    impl Default for PhysicalDeviceYcbcrImageMipmapsFeaturesNV<'_> {
        fn default() -> Self {
            Self {
                s_type: Self::STRUCTURE_TYPE,
                p_next: ptr::null_mut(),
                ycbcr_image_mipmaps: Default::default(),
                _marker: PhantomData,
            }
        }
    }

    impl<'a> PhysicalDeviceYcbcrImageMipmapsFeaturesNV<'a> {
        #[inline]
        pub fn ycbcr_image_mipmaps(mut self, ycbcr_image_mipmaps: bool) -> Self {
            self.ycbcr_image_mipmaps = ycbcr_image_mipmaps.into();
            self
        }
    }

    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/VkYcbcrImageMipmapsImageFormatPropertiesNV.html>
    #[repr(C)]
    #[derive(Copy, Clone)]
    #[must_use]
    pub struct YcbcrImageMipmapsImageFormatPropertiesNV<'a> {
        pub s_type: StructureType,
        pub p_next: *mut c_void,
        pub multi_level_views: Bool32,
        pub multi_level_ycbcr_conversion: Bool32,
        pub precise_level_dimensions: Bool32,
        pub _marker: PhantomData<&'a ()>,
    }

    #[cfg(feature = "debug")]
    impl fmt::Debug for YcbcrImageMipmapsImageFormatPropertiesNV<'_> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("YcbcrImageMipmapsImageFormatPropertiesNV")
                .field("s_type", &self.s_type)
                .field("p_next", &self.p_next)
                .field("multi_level_views", &self.multi_level_views)
                .field("multi_level_ycbcr_conversion", &self.multi_level_ycbcr_conversion)
                .field("precise_level_dimensions", &self.precise_level_dimensions)
                .finish()
        }
    }

    unsafe impl<'a> TaggedStructure<'a> for YcbcrImageMipmapsImageFormatPropertiesNV<'a> {
        const STRUCTURE_TYPE: StructureType = StructureType::YCBCR_IMAGE_MIPMAPS_IMAGE_FORMAT_PROPERTIES_NV;
    }

    unsafe impl Extends<ImageFormatProperties2<'_>> for YcbcrImageMipmapsImageFormatPropertiesNV<'_> {}

    impl Default for YcbcrImageMipmapsImageFormatPropertiesNV<'_> {
        fn default() -> Self {
            Self {
                s_type: Self::STRUCTURE_TYPE,
                p_next: ptr::null_mut(),
                multi_level_views: Default::default(),
                multi_level_ycbcr_conversion: Default::default(),
                precise_level_dimensions: Default::default(),
                _marker: PhantomData,
            }
        }
    }

    impl<'a> YcbcrImageMipmapsImageFormatPropertiesNV<'a> {
        #[inline]
        pub fn multi_level_views(mut self, multi_level_views: bool) -> Self {
            self.multi_level_views = multi_level_views.into();
            self
        }

        #[inline]
        pub fn multi_level_ycbcr_conversion(mut self, multi_level_ycbcr_conversion: bool) -> Self {
            self.multi_level_ycbcr_conversion = multi_level_ycbcr_conversion.into();
            self
        }

        #[inline]
        pub fn precise_level_dimensions(mut self, precise_level_dimensions: bool) -> Self {
            self.precise_level_dimensions = precise_level_dimensions.into();
            self
        }
    }
}

#[cfg(feature = "ffi")]
pub(super) mod ffi {
    #![allow(non_camel_case_types)]
    use super::defs::*;

    pub type VkPhysicalDeviceYcbcrImageMipmapsFeaturesNV = PhysicalDeviceYcbcrImageMipmapsFeaturesNV<'static>;
    pub type VkYcbcrImageMipmapsImageFormatPropertiesNV = YcbcrImageMipmapsImageFormatPropertiesNV<'static>;
    impl PhysicalDeviceYcbcrImageMipmapsFeaturesNV<'_> {
        #[inline]
        pub unsafe fn drop_lifetime_for_ffi(&self) -> &VkPhysicalDeviceYcbcrImageMipmapsFeaturesNV {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl YcbcrImageMipmapsImageFormatPropertiesNV<'_> {
        #[inline]
        pub unsafe fn drop_lifetime_for_ffi(&self) -> &VkYcbcrImageMipmapsImageFormatPropertiesNV {
            unsafe { core::mem::transmute(self) }
        }
    }
}
