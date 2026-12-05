//! <https://registry.khronos.org/vulkan/specs/latest/man/html/VK_EXT_shader_early_and_late_fragment_tests.html>
#![allow(unused_imports)]
use crate::{vk::Result as VkResult, vk::*, *};
use core::ffi::{CStr, c_char, c_int, c_void};
use core::mem::transmute;
use core::ptr;

pub const EXTENSION_NAME: &CStr = c"VK_EXT_shader_early_and_late_fragment_tests";

pub(super) mod defs {
    #![allow(non_camel_case_types, unused_imports)]
    use crate::{vk::*, *};
    use core::ffi::{CStr, c_char, c_int, c_void};
    use core::fmt;
    use core::marker::PhantomData;
    use core::ptr;

    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/VkPhysicalDeviceShaderEarlyAndLateFragmentTestsFeaturesEXT.html>
    #[repr(C)]
    #[derive(Copy, Clone)]
    #[must_use]
    pub struct PhysicalDeviceShaderEarlyAndLateFragmentTestsFeaturesEXT<'a> {
        pub s_type: StructureType,
        pub p_next: *mut c_void,
        pub shader_early_and_late_fragment_tests: Bool32,
        pub _marker: PhantomData<&'a ()>,
    }

    #[cfg(feature = "debug")]
    impl fmt::Debug for PhysicalDeviceShaderEarlyAndLateFragmentTestsFeaturesEXT<'_> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("PhysicalDeviceShaderEarlyAndLateFragmentTestsFeaturesEXT")
                .field("s_type", &self.s_type)
                .field("p_next", &self.p_next)
                .field(
                    "shader_early_and_late_fragment_tests",
                    &self.shader_early_and_late_fragment_tests,
                )
                .finish()
        }
    }

    unsafe impl<'a> TaggedStructure<'a> for PhysicalDeviceShaderEarlyAndLateFragmentTestsFeaturesEXT<'a> {
        const STRUCTURE_TYPE: StructureType =
            StructureType::PHYSICAL_DEVICE_SHADER_EARLY_AND_LATE_FRAGMENT_TESTS_FEATURES_EXT;
    }

    unsafe impl Extends<PhysicalDeviceFeatures2<'_>> for PhysicalDeviceShaderEarlyAndLateFragmentTestsFeaturesEXT<'_> {}
    unsafe impl Extends<DeviceCreateInfo<'_>> for PhysicalDeviceShaderEarlyAndLateFragmentTestsFeaturesEXT<'_> {}

    impl Default for PhysicalDeviceShaderEarlyAndLateFragmentTestsFeaturesEXT<'_> {
        fn default() -> Self {
            Self {
                s_type: Self::STRUCTURE_TYPE,
                p_next: ptr::null_mut(),
                shader_early_and_late_fragment_tests: Default::default(),
                _marker: PhantomData,
            }
        }
    }

    impl<'a> PhysicalDeviceShaderEarlyAndLateFragmentTestsFeaturesEXT<'a> {
        #[inline]
        pub fn shader_early_and_late_fragment_tests(mut self, shader_early_and_late_fragment_tests: bool) -> Self {
            self.shader_early_and_late_fragment_tests = shader_early_and_late_fragment_tests.into();
            self
        }
    }
}

#[cfg(feature = "ffi")]
pub(super) mod ffi {
    #![allow(non_camel_case_types)]
    use super::defs::*;

    pub type VkPhysicalDeviceShaderEarlyAndLateFragmentTestsFeaturesEXT =
        PhysicalDeviceShaderEarlyAndLateFragmentTestsFeaturesEXT<'static>;
    impl PhysicalDeviceShaderEarlyAndLateFragmentTestsFeaturesEXT<'_> {
        #[inline]
        pub unsafe fn drop_lifetime_for_ffi(&self) -> &VkPhysicalDeviceShaderEarlyAndLateFragmentTestsFeaturesEXT {
            unsafe { core::mem::transmute(self) }
        }
    }
}
