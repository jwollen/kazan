//! <https://registry.khronos.org/vulkan/specs/latest/man/html/VK_EXT_external_semaphore_drm_syncobj.html>
#![allow(unused_imports)]
use crate::{vk::Result as VkResult, vk::*, *};
use core::ffi::{CStr, c_char, c_int, c_void};
use core::mem::transmute;
use core::ptr;

pub const EXTENSION_NAME: &CStr = c"VK_EXT_external_semaphore_drm_syncobj";

pub(super) mod defs {
    #![allow(non_camel_case_types, unused_imports)]
    use crate::{vk::*, *};
    use core::ffi::{CStr, c_char, c_int, c_void};
    use core::fmt;
    use core::marker::PhantomData;
    use core::ptr;

    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/VkPhysicalDeviceExternalSemaphoreDrmSyncobjFeaturesEXT.html>
    #[repr(C)]
    #[derive(Copy, Clone)]
    #[must_use]
    pub struct PhysicalDeviceExternalSemaphoreDrmSyncobjFeaturesEXT<'a> {
        pub s_type: StructureType,
        pub p_next: *mut c_void,
        pub external_semaphore_drm_syncobj: Bool32,
        pub _marker: PhantomData<&'a ()>,
    }

    #[cfg(feature = "debug")]
    impl fmt::Debug for PhysicalDeviceExternalSemaphoreDrmSyncobjFeaturesEXT<'_> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("PhysicalDeviceExternalSemaphoreDrmSyncobjFeaturesEXT")
                .field("s_type", &self.s_type)
                .field("p_next", &self.p_next)
                .field("external_semaphore_drm_syncobj", &self.external_semaphore_drm_syncobj)
                .finish()
        }
    }

    unsafe impl<'a> TaggedStructure<'a> for PhysicalDeviceExternalSemaphoreDrmSyncobjFeaturesEXT<'a> {
        const STRUCTURE_TYPE: StructureType =
            StructureType::PHYSICAL_DEVICE_EXTERNAL_SEMAPHORE_DRM_SYNCOBJ_FEATURES_EXT;
    }

    unsafe impl Extends<PhysicalDeviceFeatures2<'_>> for PhysicalDeviceExternalSemaphoreDrmSyncobjFeaturesEXT<'_> {}
    unsafe impl Extends<DeviceCreateInfo<'_>> for PhysicalDeviceExternalSemaphoreDrmSyncobjFeaturesEXT<'_> {}

    impl Default for PhysicalDeviceExternalSemaphoreDrmSyncobjFeaturesEXT<'_> {
        fn default() -> Self {
            Self {
                s_type: Self::STRUCTURE_TYPE,
                p_next: ptr::null_mut(),
                external_semaphore_drm_syncobj: Default::default(),
                _marker: PhantomData,
            }
        }
    }

    impl<'a> PhysicalDeviceExternalSemaphoreDrmSyncobjFeaturesEXT<'a> {
        #[inline]
        pub fn external_semaphore_drm_syncobj(mut self, external_semaphore_drm_syncobj: bool) -> Self {
            self.external_semaphore_drm_syncobj = external_semaphore_drm_syncobj.into();
            self
        }
    }
}

#[cfg(feature = "ffi")]
pub(super) mod ffi {
    #![allow(non_camel_case_types)]
    use super::defs::*;

    pub type VkPhysicalDeviceExternalSemaphoreDrmSyncobjFeaturesEXT =
        PhysicalDeviceExternalSemaphoreDrmSyncobjFeaturesEXT<'static>;
    impl PhysicalDeviceExternalSemaphoreDrmSyncobjFeaturesEXT<'_> {
        #[inline]
        pub unsafe fn drop_lifetime_for_ffi(&self) -> &VkPhysicalDeviceExternalSemaphoreDrmSyncobjFeaturesEXT {
            unsafe { core::mem::transmute(self) }
        }
    }
}
