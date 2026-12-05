//! <https://registry.khronos.org/vulkan/specs/latest/man/html/VK_NV_cooperative_vector.html>
#![allow(unused_imports)]
use crate::{vk::Result as VkResult, vk::*, *};
use core::ffi::{CStr, c_char, c_int, c_void};
use core::mem::transmute;
use core::ptr;

pub const EXTENSION_NAME: &CStr = c"VK_NV_cooperative_vector";

pub(super) mod defs {
    #![allow(non_camel_case_types, unused_imports)]
    use crate::{vk::*, *};
    use core::ffi::{CStr, c_char, c_int, c_void};
    use core::fmt;
    use core::marker::PhantomData;
    use core::ptr;

    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/VkCooperativeVectorMatrixLayoutNV.html>
    pub type CooperativeVectorMatrixLayoutNV = CooperativeVectorMatrixLayoutEXT;
    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/VkCooperativeVectorPropertiesNV.html>
    pub type CooperativeVectorPropertiesNV<'a> = CooperativeVectorPropertiesEXT<'a>;
    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/VkPhysicalDeviceCooperativeVectorPropertiesNV.html>
    pub type PhysicalDeviceCooperativeVectorPropertiesNV<'a> = PhysicalDeviceCooperativeVectorPropertiesEXT<'a>;
    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/VkConvertCooperativeVectorMatrixInfoNV.html>
    pub type ConvertCooperativeVectorMatrixInfoNV<'a> = ConvertCooperativeVectorMatrixInfoEXT<'a>;
    pub type PFN_vkGetPhysicalDeviceCooperativeVectorPropertiesNV =
        PFN_vkGetPhysicalDeviceCooperativeVectorPropertiesEXT;
    pub type PFN_vkConvertCooperativeVectorMatrixNV = PFN_vkConvertCooperativeVectorMatrixEXT;
    pub type PFN_vkCmdConvertCooperativeVectorMatrixNV = PFN_vkCmdConvertCooperativeVectorMatrixEXT;

    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/VkPhysicalDeviceCooperativeVectorFeaturesNV.html>
    #[repr(C)]
    #[derive(Copy, Clone)]
    #[must_use]
    pub struct PhysicalDeviceCooperativeVectorFeaturesNV<'a> {
        pub s_type: StructureType,
        pub p_next: *mut c_void,
        pub cooperative_vector: Bool32,
        pub cooperative_vector_training: Bool32,
        pub _marker: PhantomData<&'a ()>,
    }

    #[cfg(feature = "debug")]
    impl fmt::Debug for PhysicalDeviceCooperativeVectorFeaturesNV<'_> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("PhysicalDeviceCooperativeVectorFeaturesNV")
                .field("s_type", &self.s_type)
                .field("p_next", &self.p_next)
                .field("cooperative_vector", &self.cooperative_vector)
                .field("cooperative_vector_training", &self.cooperative_vector_training)
                .finish()
        }
    }

    unsafe impl<'a> TaggedStructure<'a> for PhysicalDeviceCooperativeVectorFeaturesNV<'a> {
        const STRUCTURE_TYPE: StructureType = StructureType::PHYSICAL_DEVICE_COOPERATIVE_VECTOR_FEATURES_NV;
    }

    unsafe impl Extends<PhysicalDeviceFeatures2<'_>> for PhysicalDeviceCooperativeVectorFeaturesNV<'_> {}
    unsafe impl Extends<DeviceCreateInfo<'_>> for PhysicalDeviceCooperativeVectorFeaturesNV<'_> {}

    impl Default for PhysicalDeviceCooperativeVectorFeaturesNV<'_> {
        fn default() -> Self {
            Self {
                s_type: Self::STRUCTURE_TYPE,
                p_next: ptr::null_mut(),
                cooperative_vector: Default::default(),
                cooperative_vector_training: Default::default(),
                _marker: PhantomData,
            }
        }
    }

    impl<'a> PhysicalDeviceCooperativeVectorFeaturesNV<'a> {
        #[inline]
        pub fn cooperative_vector(mut self, cooperative_vector: bool) -> Self {
            self.cooperative_vector = cooperative_vector.into();
            self
        }

        #[inline]
        pub fn cooperative_vector_training(mut self, cooperative_vector_training: bool) -> Self {
            self.cooperative_vector_training = cooperative_vector_training.into();
            self
        }
    }
}

#[cfg(feature = "ffi")]
pub(super) mod ffi {
    #![allow(non_camel_case_types)]
    use super::defs::*;

    pub type VkPhysicalDeviceCooperativeVectorFeaturesNV = PhysicalDeviceCooperativeVectorFeaturesNV<'static>;
    pub type VkCooperativeVectorMatrixLayoutNV = CooperativeVectorMatrixLayoutNV;
    pub type VkCooperativeVectorPropertiesNV = CooperativeVectorPropertiesNV<'static>;
    pub type VkPhysicalDeviceCooperativeVectorPropertiesNV = PhysicalDeviceCooperativeVectorPropertiesNV<'static>;
    pub type VkConvertCooperativeVectorMatrixInfoNV = ConvertCooperativeVectorMatrixInfoNV<'static>;
    impl PhysicalDeviceCooperativeVectorFeaturesNV<'_> {
        #[inline]
        pub unsafe fn drop_lifetime_for_ffi(&self) -> &VkPhysicalDeviceCooperativeVectorFeaturesNV {
            unsafe { core::mem::transmute(self) }
        }
    }
}

pub struct InstanceFn {
    get_physical_device_cooperative_vector_properties: PFN_vkGetPhysicalDeviceCooperativeVectorPropertiesEXT,
}

impl LoadInstanceFn for InstanceFn {
    unsafe fn load_with(
        load: impl Fn(&CStr) -> Option<PFN_vkVoidFunction>,
    ) -> core::result::Result<Self, MissingEntryPointError> {
        unsafe {
            Ok(Self {
                get_physical_device_cooperative_vector_properties: transmute(
                    load(c"vkGetPhysicalDeviceCooperativeVectorPropertiesNV").ok_or(MissingEntryPointError)?,
                ),
            })
        }
    }
}

impl InstanceFn {
    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceCooperativeVectorPropertiesNV.html>
    #[inline]
    pub unsafe fn get_physical_device_cooperative_vector_properties<'a>(
        &self,
        physical_device: PhysicalDevice,
        mut properties: impl EnumerateInto<CooperativeVectorPropertiesEXT<'a>>,
    ) -> crate::Result<()> {
        unsafe {
            let call = |property_count, properties| {
                let result = (self.get_physical_device_cooperative_vector_properties)(
                    physical_device,
                    property_count,
                    properties as _,
                );

                match result {
                    VkResult::SUCCESS => Ok(()),
                    VkResult::INCOMPLETE => Ok(()),
                    err => Err(err),
                }
            };
            let mut len = 0;
            call(&mut len, std::ptr::null_mut())?;
            let capacity = len.try_into().expect("failed to convert `N` to usize");
            let properties_buf = properties.reserve(capacity);
            len = properties_buf.len().try_into().unwrap();
            let result = call(&mut len, properties_buf.as_mut_ptr() as *mut _)?;
            properties.set_len(len.try_into().unwrap());
            Ok(result)
        }
    }
}

pub struct DeviceFn {
    convert_cooperative_vector_matrix: PFN_vkConvertCooperativeVectorMatrixEXT,
    cmd_convert_cooperative_vector_matrix: PFN_vkCmdConvertCooperativeVectorMatrixEXT,
}

impl LoadDeviceFn for DeviceFn {
    unsafe fn load_with(
        load: impl Fn(&CStr) -> Option<PFN_vkVoidFunction>,
    ) -> core::result::Result<Self, MissingEntryPointError> {
        unsafe {
            Ok(Self {
                convert_cooperative_vector_matrix: transmute(
                    load(c"vkConvertCooperativeVectorMatrixNV").ok_or(MissingEntryPointError)?,
                ),
                cmd_convert_cooperative_vector_matrix: transmute(
                    load(c"vkCmdConvertCooperativeVectorMatrixNV").ok_or(MissingEntryPointError)?,
                ),
            })
        }
    }
}

impl DeviceFn {
    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/vkConvertCooperativeVectorMatrixNV.html>
    #[inline]
    pub unsafe fn convert_cooperative_vector_matrix(
        &self,
        device: Device,
        info: &ConvertCooperativeVectorMatrixInfoEXT<'_>,
    ) -> crate::Result<()> {
        unsafe {
            let result = (self.convert_cooperative_vector_matrix)(device, info);

            match result {
                VkResult::SUCCESS => Ok(()),
                err => Err(err),
            }
        }
    }

    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdConvertCooperativeVectorMatrixNV.html>
    #[inline]
    pub unsafe fn cmd_convert_cooperative_vector_matrix(
        &self,
        command_buffer: CommandBuffer,
        infos: &[ConvertCooperativeVectorMatrixInfoEXT<'_>],
    ) {
        unsafe {
            (self.cmd_convert_cooperative_vector_matrix)(
                command_buffer,
                infos.len().try_into().unwrap(),
                infos.as_ptr() as _,
            )
        }
    }
}
