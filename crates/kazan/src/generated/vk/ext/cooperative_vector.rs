//! <https://registry.khronos.org/vulkan/specs/latest/man/html/VK_EXT_cooperative_vector.html>
#![allow(unused_imports)]
use crate::{vk::Result as VkResult, vk::*, *};
use core::ffi::{CStr, c_char, c_int, c_void};
use core::mem::transmute;
use core::ptr;

pub const EXTENSION_NAME: &CStr = c"VK_EXT_cooperative_vector";

pub(super) mod defs {
    #![allow(non_camel_case_types, unused_imports)]
    use crate::{vk::*, *};
    use core::ffi::{CStr, c_char, c_int, c_void};
    use core::fmt;
    use core::marker::PhantomData;
    use core::ptr;

    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/VkPhysicalDeviceCooperativeVectorFeaturesEXT.html>
    #[repr(C)]
    #[derive(Copy, Clone)]
    #[must_use]
    pub struct PhysicalDeviceCooperativeVectorFeaturesEXT<'a> {
        pub s_type: StructureType,
        pub p_next: *mut c_void,
        pub cooperative_vector: Bool32,
        pub cooperative_vector_training: Bool32,
        pub cooperative_vector_robust_buffer_access: Bool32,
        pub _marker: PhantomData<&'a ()>,
    }

    #[cfg(feature = "debug")]
    impl fmt::Debug for PhysicalDeviceCooperativeVectorFeaturesEXT<'_> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("PhysicalDeviceCooperativeVectorFeaturesEXT")
                .field("s_type", &self.s_type)
                .field("p_next", &self.p_next)
                .field("cooperative_vector", &self.cooperative_vector)
                .field("cooperative_vector_training", &self.cooperative_vector_training)
                .field(
                    "cooperative_vector_robust_buffer_access",
                    &self.cooperative_vector_robust_buffer_access,
                )
                .finish()
        }
    }

    unsafe impl<'a> TaggedStructure<'a> for PhysicalDeviceCooperativeVectorFeaturesEXT<'a> {
        const STRUCTURE_TYPE: StructureType = StructureType::PHYSICAL_DEVICE_COOPERATIVE_VECTOR_FEATURES_EXT;
    }

    unsafe impl Extends<PhysicalDeviceFeatures2<'_>> for PhysicalDeviceCooperativeVectorFeaturesEXT<'_> {}
    unsafe impl Extends<DeviceCreateInfo<'_>> for PhysicalDeviceCooperativeVectorFeaturesEXT<'_> {}

    impl Default for PhysicalDeviceCooperativeVectorFeaturesEXT<'_> {
        fn default() -> Self {
            Self {
                s_type: Self::STRUCTURE_TYPE,
                p_next: ptr::null_mut(),
                cooperative_vector: Default::default(),
                cooperative_vector_training: Default::default(),
                cooperative_vector_robust_buffer_access: Default::default(),
                _marker: PhantomData,
            }
        }
    }

    impl<'a> PhysicalDeviceCooperativeVectorFeaturesEXT<'a> {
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

        #[inline]
        pub fn cooperative_vector_robust_buffer_access(
            mut self,
            cooperative_vector_robust_buffer_access: bool,
        ) -> Self {
            self.cooperative_vector_robust_buffer_access = cooperative_vector_robust_buffer_access.into();
            self
        }
    }

    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/VkCooperativeVectorPropertiesEXT.html>
    #[repr(C)]
    #[derive(Copy, Clone)]
    #[must_use]
    pub struct CooperativeVectorPropertiesEXT<'a> {
        pub s_type: StructureType,
        pub p_next: *mut c_void,
        pub input_type: ComponentTypeKHR,
        pub input_interpretation: ComponentTypeKHR,
        pub matrix_interpretation: ComponentTypeKHR,
        pub bias_interpretation: ComponentTypeKHR,
        pub result_type: ComponentTypeKHR,
        pub transpose: Bool32,
        pub _marker: PhantomData<&'a ()>,
    }

    #[cfg(feature = "debug")]
    impl fmt::Debug for CooperativeVectorPropertiesEXT<'_> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("CooperativeVectorPropertiesEXT")
                .field("s_type", &self.s_type)
                .field("p_next", &self.p_next)
                .field("input_type", &self.input_type)
                .field("input_interpretation", &self.input_interpretation)
                .field("matrix_interpretation", &self.matrix_interpretation)
                .field("bias_interpretation", &self.bias_interpretation)
                .field("result_type", &self.result_type)
                .field("transpose", &self.transpose)
                .finish()
        }
    }

    unsafe impl<'a> TaggedStructure<'a> for CooperativeVectorPropertiesEXT<'a> {
        const STRUCTURE_TYPE: StructureType = StructureType::COOPERATIVE_VECTOR_PROPERTIES_EXT;
    }

    impl Default for CooperativeVectorPropertiesEXT<'_> {
        fn default() -> Self {
            Self {
                s_type: Self::STRUCTURE_TYPE,
                p_next: ptr::null_mut(),
                input_type: Default::default(),
                input_interpretation: Default::default(),
                matrix_interpretation: Default::default(),
                bias_interpretation: Default::default(),
                result_type: Default::default(),
                transpose: Default::default(),
                _marker: PhantomData,
            }
        }
    }

    impl<'a> CooperativeVectorPropertiesEXT<'a> {
        #[inline]
        pub fn input_type(mut self, input_type: ComponentTypeKHR) -> Self {
            self.input_type = input_type;
            self
        }

        #[inline]
        pub fn input_interpretation(mut self, input_interpretation: ComponentTypeKHR) -> Self {
            self.input_interpretation = input_interpretation;
            self
        }

        #[inline]
        pub fn matrix_interpretation(mut self, matrix_interpretation: ComponentTypeKHR) -> Self {
            self.matrix_interpretation = matrix_interpretation;
            self
        }

        #[inline]
        pub fn bias_interpretation(mut self, bias_interpretation: ComponentTypeKHR) -> Self {
            self.bias_interpretation = bias_interpretation;
            self
        }

        #[inline]
        pub fn result_type(mut self, result_type: ComponentTypeKHR) -> Self {
            self.result_type = result_type;
            self
        }

        #[inline]
        pub fn transpose(mut self, transpose: bool) -> Self {
            self.transpose = transpose.into();
            self
        }
    }

    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/VkPhysicalDeviceCooperativeVectorPropertiesEXT.html>
    #[repr(C)]
    #[derive(Copy, Clone)]
    #[must_use]
    pub struct PhysicalDeviceCooperativeVectorPropertiesEXT<'a> {
        pub s_type: StructureType,
        pub p_next: *mut c_void,
        pub cooperative_vector_supported_stages: ShaderStageFlags,
        pub cooperative_vector_training_float16_accumulation: Bool32,
        pub cooperative_vector_training_float32_accumulation: Bool32,
        pub max_cooperative_vector_components: u32,
        pub _marker: PhantomData<&'a ()>,
    }

    #[cfg(feature = "debug")]
    impl fmt::Debug for PhysicalDeviceCooperativeVectorPropertiesEXT<'_> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("PhysicalDeviceCooperativeVectorPropertiesEXT")
                .field("s_type", &self.s_type)
                .field("p_next", &self.p_next)
                .field(
                    "cooperative_vector_supported_stages",
                    &self.cooperative_vector_supported_stages,
                )
                .field(
                    "cooperative_vector_training_float16_accumulation",
                    &self.cooperative_vector_training_float16_accumulation,
                )
                .field(
                    "cooperative_vector_training_float32_accumulation",
                    &self.cooperative_vector_training_float32_accumulation,
                )
                .field(
                    "max_cooperative_vector_components",
                    &self.max_cooperative_vector_components,
                )
                .finish()
        }
    }

    unsafe impl<'a> TaggedStructure<'a> for PhysicalDeviceCooperativeVectorPropertiesEXT<'a> {
        const STRUCTURE_TYPE: StructureType = StructureType::PHYSICAL_DEVICE_COOPERATIVE_VECTOR_PROPERTIES_EXT;
    }

    unsafe impl Extends<PhysicalDeviceProperties2<'_>> for PhysicalDeviceCooperativeVectorPropertiesEXT<'_> {}

    impl Default for PhysicalDeviceCooperativeVectorPropertiesEXT<'_> {
        fn default() -> Self {
            Self {
                s_type: Self::STRUCTURE_TYPE,
                p_next: ptr::null_mut(),
                cooperative_vector_supported_stages: Default::default(),
                cooperative_vector_training_float16_accumulation: Default::default(),
                cooperative_vector_training_float32_accumulation: Default::default(),
                max_cooperative_vector_components: Default::default(),
                _marker: PhantomData,
            }
        }
    }

    impl<'a> PhysicalDeviceCooperativeVectorPropertiesEXT<'a> {
        #[inline]
        pub fn cooperative_vector_supported_stages(
            mut self,
            cooperative_vector_supported_stages: ShaderStageFlags,
        ) -> Self {
            self.cooperative_vector_supported_stages = cooperative_vector_supported_stages;
            self
        }

        #[inline]
        pub fn cooperative_vector_training_float16_accumulation(
            mut self,
            cooperative_vector_training_float16_accumulation: bool,
        ) -> Self {
            self.cooperative_vector_training_float16_accumulation =
                cooperative_vector_training_float16_accumulation.into();
            self
        }

        #[inline]
        pub fn cooperative_vector_training_float32_accumulation(
            mut self,
            cooperative_vector_training_float32_accumulation: bool,
        ) -> Self {
            self.cooperative_vector_training_float32_accumulation =
                cooperative_vector_training_float32_accumulation.into();
            self
        }

        #[inline]
        pub fn max_cooperative_vector_components(mut self, max_cooperative_vector_components: u32) -> Self {
            self.max_cooperative_vector_components = max_cooperative_vector_components;
            self
        }
    }

    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/VkConvertCooperativeVectorMatrixInfoEXT.html>
    #[repr(C)]
    #[derive(Copy, Clone)]
    #[must_use]
    pub struct ConvertCooperativeVectorMatrixInfoEXT<'a> {
        pub s_type: StructureType,
        pub p_next: *const c_void,
        pub src_size: usize,
        pub src_data: DeviceOrHostAddressConstKHR<'a>,
        pub p_dst_size: *mut usize,
        pub dst_data: DeviceOrHostAddressKHR<'a>,
        pub src_component_type: ComponentTypeKHR,
        pub dst_component_type: ComponentTypeKHR,
        pub num_rows: u32,
        pub num_columns: u32,
        pub src_layout: CooperativeVectorMatrixLayoutEXT,
        pub src_stride: usize,
        pub dst_layout: CooperativeVectorMatrixLayoutEXT,
        pub dst_stride: usize,
        pub _marker: PhantomData<&'a ()>,
    }

    #[cfg(feature = "debug")]
    impl fmt::Debug for ConvertCooperativeVectorMatrixInfoEXT<'_> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("ConvertCooperativeVectorMatrixInfoEXT")
                .field("s_type", &self.s_type)
                .field("p_next", &self.p_next)
                .field("src_size", &self.src_size)
                .field("src_data", &self.src_data)
                .field("p_dst_size", &self.p_dst_size)
                .field("dst_data", &self.dst_data)
                .field("src_component_type", &self.src_component_type)
                .field("dst_component_type", &self.dst_component_type)
                .field("num_rows", &self.num_rows)
                .field("num_columns", &self.num_columns)
                .field("src_layout", &self.src_layout)
                .field("src_stride", &self.src_stride)
                .field("dst_layout", &self.dst_layout)
                .field("dst_stride", &self.dst_stride)
                .finish()
        }
    }

    unsafe impl<'a> TaggedStructure<'a> for ConvertCooperativeVectorMatrixInfoEXT<'a> {
        const STRUCTURE_TYPE: StructureType = StructureType::CONVERT_COOPERATIVE_VECTOR_MATRIX_INFO_EXT;
    }

    impl Default for ConvertCooperativeVectorMatrixInfoEXT<'_> {
        fn default() -> Self {
            Self {
                s_type: Self::STRUCTURE_TYPE,
                p_next: ptr::null(),
                src_size: Default::default(),
                src_data: Default::default(),
                p_dst_size: ptr::null_mut(),
                dst_data: Default::default(),
                src_component_type: Default::default(),
                dst_component_type: Default::default(),
                num_rows: Default::default(),
                num_columns: Default::default(),
                src_layout: Default::default(),
                src_stride: Default::default(),
                dst_layout: Default::default(),
                dst_stride: Default::default(),
                _marker: PhantomData,
            }
        }
    }

    impl<'a> ConvertCooperativeVectorMatrixInfoEXT<'a> {
        #[inline]
        pub fn src_size(mut self, src_size: usize) -> Self {
            self.src_size = src_size;
            self
        }

        #[inline]
        pub fn src_data(mut self, src_data: DeviceOrHostAddressConstKHR<'a>) -> Self {
            self.src_data = src_data;
            self
        }

        #[inline]
        pub fn dst_size(mut self, dst_size: &'a mut usize) -> Self {
            self.p_dst_size = dst_size;
            self
        }

        #[inline]
        pub fn dst_data(mut self, dst_data: DeviceOrHostAddressKHR<'a>) -> Self {
            self.dst_data = dst_data;
            self
        }

        #[inline]
        pub fn src_component_type(mut self, src_component_type: ComponentTypeKHR) -> Self {
            self.src_component_type = src_component_type;
            self
        }

        #[inline]
        pub fn dst_component_type(mut self, dst_component_type: ComponentTypeKHR) -> Self {
            self.dst_component_type = dst_component_type;
            self
        }

        #[inline]
        pub fn num_rows(mut self, num_rows: u32) -> Self {
            self.num_rows = num_rows;
            self
        }

        #[inline]
        pub fn num_columns(mut self, num_columns: u32) -> Self {
            self.num_columns = num_columns;
            self
        }

        #[inline]
        pub fn src_layout(mut self, src_layout: CooperativeVectorMatrixLayoutEXT) -> Self {
            self.src_layout = src_layout;
            self
        }

        #[inline]
        pub fn src_stride(mut self, src_stride: usize) -> Self {
            self.src_stride = src_stride;
            self
        }

        #[inline]
        pub fn dst_layout(mut self, dst_layout: CooperativeVectorMatrixLayoutEXT) -> Self {
            self.dst_layout = dst_layout;
            self
        }

        #[inline]
        pub fn dst_stride(mut self, dst_stride: usize) -> Self {
            self.dst_stride = dst_stride;
            self
        }
    }

    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/VkCooperativeVectorMatrixLayoutEXT.html>
    #[repr(transparent)]
    #[derive(Copy, Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct CooperativeVectorMatrixLayoutEXT(i32);

    impl CooperativeVectorMatrixLayoutEXT {
        #[inline]
        pub const fn from_raw(x: i32) -> Self {
            Self(x)
        }
        #[inline]
        pub const fn as_raw(self) -> i32 {
            self.0
        }

        pub const ROW_MAJOR_EXT: Self = Self(0);
        pub const COLUMN_MAJOR_EXT: Self = Self(1);
        pub const INFERENCING_OPTIMAL_EXT: Self = Self(2);
        pub const TRAINING_OPTIMAL_EXT: Self = Self(3);

        // VK_NV_cooperative_vector
        pub const ROW_MAJOR_NV: Self = Self::ROW_MAJOR_EXT;
        pub const COLUMN_MAJOR_NV: Self = Self::COLUMN_MAJOR_EXT;
        pub const INFERENCING_OPTIMAL_NV: Self = Self::INFERENCING_OPTIMAL_EXT;
        pub const TRAINING_OPTIMAL_NV: Self = Self::TRAINING_OPTIMAL_EXT;
    }

    impl fmt::Debug for CooperativeVectorMatrixLayoutEXT {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            let name = match *self {
                Self::ROW_MAJOR_EXT => Some("ROW_MAJOR_EXT"),
                Self::COLUMN_MAJOR_EXT => Some("COLUMN_MAJOR_EXT"),
                Self::INFERENCING_OPTIMAL_EXT => Some("INFERENCING_OPTIMAL_EXT"),
                Self::TRAINING_OPTIMAL_EXT => Some("TRAINING_OPTIMAL_EXT"),
                _ => None,
            };
            if let Some(name) = name {
                f.write_str(name)
            } else {
                self.0.fmt(f)
            }
        }
    }

    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceCooperativeVectorPropertiesEXT.html>
    pub type PFN_vkGetPhysicalDeviceCooperativeVectorPropertiesEXT = unsafe extern "system" fn(
        physical_device: PhysicalDevice,
        p_property_count: *mut u32,
        p_properties: *mut CooperativeVectorPropertiesEXT<'_>,
    ) -> vk::Result;
    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/vkConvertCooperativeVectorMatrixEXT.html>
    pub type PFN_vkConvertCooperativeVectorMatrixEXT = unsafe extern "system" fn(
        device: Device,
        p_info: *const ConvertCooperativeVectorMatrixInfoEXT<'_>,
    ) -> vk::Result;
    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdConvertCooperativeVectorMatrixEXT.html>
    pub type PFN_vkCmdConvertCooperativeVectorMatrixEXT = unsafe extern "system" fn(
        command_buffer: CommandBuffer,
        info_count: u32,
        p_infos: *const ConvertCooperativeVectorMatrixInfoEXT<'_>,
    );
}

#[cfg(feature = "ffi")]
pub(super) mod ffi {
    #![allow(non_camel_case_types)]
    use super::defs::*;

    pub type VkPhysicalDeviceCooperativeVectorFeaturesEXT = PhysicalDeviceCooperativeVectorFeaturesEXT<'static>;
    pub type VkCooperativeVectorPropertiesEXT = CooperativeVectorPropertiesEXT<'static>;
    pub type VkPhysicalDeviceCooperativeVectorPropertiesEXT = PhysicalDeviceCooperativeVectorPropertiesEXT<'static>;
    pub type VkConvertCooperativeVectorMatrixInfoEXT = ConvertCooperativeVectorMatrixInfoEXT<'static>;
    pub type VkCooperativeVectorMatrixLayoutEXT = CooperativeVectorMatrixLayoutEXT;
    impl PhysicalDeviceCooperativeVectorFeaturesEXT<'_> {
        #[inline]
        pub unsafe fn drop_lifetime_for_ffi(&self) -> &VkPhysicalDeviceCooperativeVectorFeaturesEXT {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl CooperativeVectorPropertiesEXT<'_> {
        #[inline]
        pub unsafe fn drop_lifetime_for_ffi(&self) -> &VkCooperativeVectorPropertiesEXT {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl PhysicalDeviceCooperativeVectorPropertiesEXT<'_> {
        #[inline]
        pub unsafe fn drop_lifetime_for_ffi(&self) -> &VkPhysicalDeviceCooperativeVectorPropertiesEXT {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl ConvertCooperativeVectorMatrixInfoEXT<'_> {
        #[inline]
        pub unsafe fn drop_lifetime_for_ffi(&self) -> &VkConvertCooperativeVectorMatrixInfoEXT {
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
                    load(c"vkGetPhysicalDeviceCooperativeVectorPropertiesEXT").ok_or(MissingEntryPointError)?,
                ),
            })
        }
    }
}

impl InstanceFn {
    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/vkGetPhysicalDeviceCooperativeVectorPropertiesEXT.html>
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
                    load(c"vkConvertCooperativeVectorMatrixEXT").ok_or(MissingEntryPointError)?,
                ),
                cmd_convert_cooperative_vector_matrix: transmute(
                    load(c"vkCmdConvertCooperativeVectorMatrixEXT").ok_or(MissingEntryPointError)?,
                ),
            })
        }
    }
}

impl DeviceFn {
    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/vkConvertCooperativeVectorMatrixEXT.html>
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

    /// <https://registry.khronos.org/vulkan/specs/latest/man/html/vkCmdConvertCooperativeVectorMatrixEXT.html>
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
