//! <https://registry.khronos.org/vulkan/specs/latest/man/html/VK_NV_application_driver_state.html>
#![allow(unused_imports)]
use crate::{vk::Result as VkResult, vk::*, *};
use core::ffi::{CStr, c_char, c_int, c_void};
use core::mem::transmute;
use core::ptr;

pub const EXTENSION_NAME: &CStr = c"VK_NV_application_driver_state";

pub(super) mod defs {
    #![allow(non_camel_case_types, unused_imports)]
    use crate::{vk::*, *};
    use core::ffi::{CStr, c_char, c_int, c_void};
    use core::fmt;
    use core::marker::PhantomData;
    use core::ptr;

    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/VkPhysicalDeviceApplicationDriverStateFeaturesNV.html>
    #[repr(C)]
    #[derive(Copy, Clone)]
    #[must_use]
    pub struct PhysicalDeviceApplicationDriverStateFeaturesNV<'a> {
        pub s_type: StructureType,
        pub p_next: *mut c_void,
        pub application_driver_state: Bool32,
        pub _marker: PhantomData<&'a ()>,
    }

    #[cfg(feature = "debug")]
    impl fmt::Debug for PhysicalDeviceApplicationDriverStateFeaturesNV<'_> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("PhysicalDeviceApplicationDriverStateFeaturesNV")
                .field("s_type", &self.s_type)
                .field("p_next", &self.p_next)
                .field("application_driver_state", &self.application_driver_state)
                .finish()
        }
    }

    unsafe impl<'a> TaggedStructure<'a> for PhysicalDeviceApplicationDriverStateFeaturesNV<'a> {
        const STRUCTURE_TYPE: StructureType = StructureType::PHYSICAL_DEVICE_APPLICATION_DRIVER_STATE_FEATURES_NV;
    }

    unsafe impl Extends<PhysicalDeviceFeatures2<'_>> for PhysicalDeviceApplicationDriverStateFeaturesNV<'_> {}
    unsafe impl Extends<DeviceCreateInfo<'_>> for PhysicalDeviceApplicationDriverStateFeaturesNV<'_> {}

    impl Default for PhysicalDeviceApplicationDriverStateFeaturesNV<'_> {
        fn default() -> Self {
            Self {
                s_type: Self::STRUCTURE_TYPE,
                p_next: ptr::null_mut(),
                application_driver_state: Default::default(),
                _marker: PhantomData,
            }
        }
    }

    impl<'a> PhysicalDeviceApplicationDriverStateFeaturesNV<'a> {
        #[inline]
        pub fn application_driver_state(mut self, application_driver_state: bool) -> Self {
            self.application_driver_state = application_driver_state.into();
            self
        }
    }

    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/VkPhysicalDeviceApplicationDriverStatePropertiesNV.html>
    #[repr(C)]
    #[derive(Copy, Clone)]
    #[must_use]
    pub struct PhysicalDeviceApplicationDriverStatePropertiesNV<'a> {
        pub s_type: StructureType,
        pub p_next: *mut c_void,
        pub driver_state_compat_uuid: [u8; UUID_SIZE as usize],
        pub _marker: PhantomData<&'a ()>,
    }

    #[cfg(feature = "debug")]
    impl fmt::Debug for PhysicalDeviceApplicationDriverStatePropertiesNV<'_> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("PhysicalDeviceApplicationDriverStatePropertiesNV")
                .field("s_type", &self.s_type)
                .field("p_next", &self.p_next)
                .field("driver_state_compat_uuid", &self.driver_state_compat_uuid)
                .finish()
        }
    }

    unsafe impl<'a> TaggedStructure<'a> for PhysicalDeviceApplicationDriverStatePropertiesNV<'a> {
        const STRUCTURE_TYPE: StructureType = StructureType::PHYSICAL_DEVICE_APPLICATION_DRIVER_STATE_PROPERTIES_NV;
    }

    unsafe impl Extends<PhysicalDeviceProperties2<'_>> for PhysicalDeviceApplicationDriverStatePropertiesNV<'_> {}

    impl Default for PhysicalDeviceApplicationDriverStatePropertiesNV<'_> {
        fn default() -> Self {
            Self {
                s_type: Self::STRUCTURE_TYPE,
                p_next: ptr::null_mut(),
                driver_state_compat_uuid: [Default::default(); _],
                _marker: PhantomData,
            }
        }
    }

    impl<'a> PhysicalDeviceApplicationDriverStatePropertiesNV<'a> {
        #[inline]
        pub fn driver_state_compat_uuid(mut self, driver_state_compat_uuid: [u8; UUID_SIZE as usize]) -> Self {
            self.driver_state_compat_uuid = driver_state_compat_uuid;
            self
        }
    }

    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/VkApplicationDriverStateRestoreInfoNV.html>
    #[repr(C)]
    #[derive(Copy, Clone)]
    #[must_use]
    pub struct ApplicationDriverStateRestoreInfoNV<'a> {
        pub s_type: StructureType,
        pub p_next: *const c_void,
        pub restore_data_size: usize,
        pub p_restore_data: *const c_void,
        pub _marker: PhantomData<&'a ()>,
    }

    #[cfg(feature = "debug")]
    impl fmt::Debug for ApplicationDriverStateRestoreInfoNV<'_> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("ApplicationDriverStateRestoreInfoNV")
                .field("s_type", &self.s_type)
                .field("p_next", &self.p_next)
                .field("restore_data_size", &self.restore_data_size)
                .field("p_restore_data", &self.p_restore_data)
                .finish()
        }
    }

    unsafe impl<'a> TaggedStructure<'a> for ApplicationDriverStateRestoreInfoNV<'a> {
        const STRUCTURE_TYPE: StructureType = StructureType::APPLICATION_DRIVER_STATE_RESTORE_INFO_NV;
    }

    impl Default for ApplicationDriverStateRestoreInfoNV<'_> {
        fn default() -> Self {
            Self {
                s_type: Self::STRUCTURE_TYPE,
                p_next: ptr::null(),
                restore_data_size: Default::default(),
                p_restore_data: ptr::null(),
                _marker: PhantomData,
            }
        }
    }

    impl<'a> ApplicationDriverStateRestoreInfoNV<'a> {
        #[inline]
        pub fn restore_data(mut self, restore_data: &'a [u8]) -> Self {
            self.restore_data_size = restore_data.len().try_into().unwrap();
            self.p_restore_data = restore_data.as_ptr() as _;
            self
        }
    }

    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetApplicationDriverStateDataNV.html>
    pub type PFN_vkGetApplicationDriverStateDataNV = unsafe extern "system" fn(
        physical_device: PhysicalDevice,
        p_data_size: *mut usize,
        p_data: *mut c_void,
    ) -> vk::Result;
    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/vkRestoreApplicationDriverStateNV.html>
    pub type PFN_vkRestoreApplicationDriverStateNV = unsafe extern "system" fn(
        physical_device: PhysicalDevice,
        p_restore_info: *const ApplicationDriverStateRestoreInfoNV<'_>,
    ) -> vk::Result;
}

#[cfg(feature = "ffi")]
pub(super) mod ffi {
    #![allow(non_camel_case_types)]
    use super::defs::*;

    pub type VkPhysicalDeviceApplicationDriverStateFeaturesNV = PhysicalDeviceApplicationDriverStateFeaturesNV<'static>;
    pub type VkPhysicalDeviceApplicationDriverStatePropertiesNV =
        PhysicalDeviceApplicationDriverStatePropertiesNV<'static>;
    pub type VkApplicationDriverStateRestoreInfoNV = ApplicationDriverStateRestoreInfoNV<'static>;
    impl PhysicalDeviceApplicationDriverStateFeaturesNV<'_> {
        #[inline]
        pub unsafe fn drop_lifetime_for_ffi(&self) -> &VkPhysicalDeviceApplicationDriverStateFeaturesNV {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl PhysicalDeviceApplicationDriverStatePropertiesNV<'_> {
        #[inline]
        pub unsafe fn drop_lifetime_for_ffi(&self) -> &VkPhysicalDeviceApplicationDriverStatePropertiesNV {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl ApplicationDriverStateRestoreInfoNV<'_> {
        #[inline]
        pub unsafe fn drop_lifetime_for_ffi(&self) -> &VkApplicationDriverStateRestoreInfoNV {
            unsafe { core::mem::transmute(self) }
        }
    }
}

pub struct InstanceFn {
    get_application_driver_state_data: PFN_vkGetApplicationDriverStateDataNV,
    restore_application_driver_state: PFN_vkRestoreApplicationDriverStateNV,
}

impl LoadInstanceFn for InstanceFn {
    unsafe fn load_with(
        load: impl Fn(&CStr) -> Option<PFN_vkVoidFunction>,
    ) -> core::result::Result<Self, MissingEntryPointError> {
        unsafe {
            Ok(Self {
                get_application_driver_state_data: transmute(
                    load(c"vkGetApplicationDriverStateDataNV").ok_or(MissingEntryPointError)?,
                ),
                restore_application_driver_state: transmute(
                    load(c"vkRestoreApplicationDriverStateNV").ok_or(MissingEntryPointError)?,
                ),
            })
        }
    }
}

impl InstanceFn {
    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetApplicationDriverStateDataNV.html>
    #[inline]
    pub unsafe fn get_application_driver_state_data(
        &self,
        physical_device: PhysicalDevice,
        mut data: impl EnumerateInto<u8>,
    ) -> crate::Result<()> {
        unsafe {
            let call = |data_size, data| {
                let result = (self.get_application_driver_state_data)(physical_device, data_size, data as _);

                match result {
                    VkResult::SUCCESS => Ok(()),
                    VkResult::INCOMPLETE => Ok(()),
                    err => Err(err),
                }
            };
            let mut len = 0;
            call(&mut len, std::ptr::null_mut())?;
            let capacity = len.try_into().expect("failed to convert `N` to usize");
            let data_buf = data.reserve(capacity);
            len = data_buf.len().try_into().unwrap();
            let result = call(&mut len, data_buf.as_mut_ptr() as *mut _)?;
            data.set_len(len.try_into().unwrap());
            Ok(result)
        }
    }

    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/vkRestoreApplicationDriverStateNV.html>
    #[inline]
    pub unsafe fn restore_application_driver_state(
        &self,
        physical_device: PhysicalDevice,
        restore_info: &ApplicationDriverStateRestoreInfoNV<'_>,
    ) -> crate::Result<()> {
        unsafe {
            let result = (self.restore_application_driver_state)(physical_device, restore_info);

            match result {
                VkResult::SUCCESS => Ok(()),
                err => Err(err),
            }
        }
    }
}
