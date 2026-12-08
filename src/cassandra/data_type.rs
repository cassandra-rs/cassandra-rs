use crate::cassandra::error::*;
use crate::cassandra::user_type::UserType;
use crate::cassandra::util::{raw_slice, Protected, ProtectedInner};
use crate::cassandra::value::ValueType;

use crate::cassandra_sys::cass_data_type_add_sub_type;
use crate::cassandra_sys::cass_data_type_add_sub_type_by_name_n;
use crate::cassandra_sys::cass_data_type_add_sub_value_type;
use crate::cassandra_sys::cass_data_type_add_sub_value_type_by_name_n;
use crate::cassandra_sys::cass_data_type_class_name;
use crate::cassandra_sys::cass_data_type_free;
use crate::cassandra_sys::cass_data_type_keyspace;
use crate::cassandra_sys::cass_data_type_new;
use crate::cassandra_sys::cass_data_type_new_from_existing;
use crate::cassandra_sys::cass_data_type_new_tuple;
use crate::cassandra_sys::cass_data_type_new_udt;
use crate::cassandra_sys::cass_data_type_set_class_name_n;
use crate::cassandra_sys::cass_data_type_set_keyspace_n;
use crate::cassandra_sys::cass_data_type_set_type_name_n;
use crate::cassandra_sys::cass_data_type_sub_data_type;
use crate::cassandra_sys::cass_data_type_sub_data_type_by_name_n;
use crate::cassandra_sys::cass_data_type_sub_type_count;
use crate::cassandra_sys::cass_data_type_sub_type_name;
use crate::cassandra_sys::cass_data_type_type;
use crate::cassandra_sys::cass_data_type_type_name;
use crate::cassandra_sys::cass_user_type_new_from_data_type;
use crate::cassandra_sys::CassDataType as _CassDataType;
use crate::cassandra_sys::CassError_;

use std::marker::PhantomData;
use std::os::raw::c_char;

/// Any Cassandra datatype. This is an owned type.
#[derive(Debug)]
pub struct DataType(*mut _CassDataType);

/// Any Cassandra datatype. This is a reference type.
//
// Borrowed from whatever descriptor contains the type, e.g., a `SchemaMeta`.
#[derive(Debug)]
pub struct ConstDataType<'a>(*const _CassDataType, PhantomData<&'a _CassDataType>);

// The underlying C types have no thread-local state, and forbids only concurrent
// mutation/free: https://datastax.github.io/cpp-driver/topics/#thread-safety
unsafe impl Send for DataType {}
unsafe impl Sync for DataType {}
unsafe impl Send for ConstDataType<'_> {}
unsafe impl Sync for ConstDataType<'_> {}

impl ProtectedInner<*mut _CassDataType> for DataType {
    fn inner(&self) -> *mut _CassDataType {
        self.0
    }
}

impl Protected<*mut _CassDataType> for DataType {
    fn build(inner: *mut _CassDataType) -> Self {
        if inner.is_null() {
            panic!("Unexpected null pointer")
        };
        DataType(inner)
    }
}

impl ProtectedInner<*const _CassDataType> for ConstDataType<'_> {
    fn inner(&self) -> *const _CassDataType {
        self.0
    }
}

impl Protected<*const _CassDataType> for ConstDataType<'_> {
    fn build(inner: *const _CassDataType) -> Self {
        if inner.is_null() {
            panic!("Unexpected null pointer")
        };
        ConstDataType(inner, PhantomData)
    }
}

impl Drop for DataType {
    /// Frees a data type instance.
    fn drop(&mut self) {
        unsafe { cass_data_type_free(self.0) }
    }
}

impl ConstDataType<'_> {
    /// Creates a new user defined type from this data type.
    ///
    /// Panics if the data type is not a UDT data type.
    pub fn new_user_type(&self) -> UserType {
        unsafe { UserType::build(cass_user_type_new_from_data_type(self.0)) }
    }
}

impl DataType {
    /// Creates a new data type with value type.
    ///
    /// Panics if the driver cannot create the data type, for example for
    /// `ValueType::UNKNOWN`.
    pub fn new(value_type: ValueType) -> Self {
        unsafe { DataType::build(cass_data_type_new(value_type.inner())) }
    }

    /// Creates a new user defined type from this data type.
    ///
    /// Panics if the data type is not a UDT data type.
    pub fn new_user_type(&self) -> UserType {
        unsafe { UserType::build(cass_user_type_new_from_data_type(self.0)) }
    }

    /// Creates a new data type from an existing data type.
    pub fn new_from_existing(&self) -> Self {
        unsafe { DataType::build(cass_data_type_new_from_existing(self.0)) }
    }

    /// Creates a new tuple data type.
    pub fn new_tuple(item_count: usize) -> Self {
        unsafe { DataType::build(cass_data_type_new_tuple(item_count)) }
    }

    /// Creates a new UDT (user defined type) data type.
    pub fn new_udt(field_count: usize) -> DataType {
        unsafe { DataType::build(cass_data_type_new_udt(field_count)) }
    }

    /// Gets the value type of the data type.
    pub fn get_type(&self) -> ValueType {
        unsafe { ValueType::build(cass_data_type_type(self.0)) }
    }

    /// Gets the type name of a UDT data type.
    ///
    /// Returns an error if the data type is not a UDT.
    pub fn type_name(&self) -> Result<String> {
        unsafe { get_string(|name, len| cass_data_type_type_name(self.0, name, len)) }
    }

    /// Sets the type name of a UDT data type.
    ///
    /// Returns an error if the data type is not a UDT.
    pub fn set_type_name(&mut self, type_name: &str) -> Result<()> {
        unsafe {
            let type_name_ptr = type_name.as_ptr() as *const c_char;
            cass_data_type_set_type_name_n(self.0, type_name_ptr, type_name.len()).to_result(())
        }
    }

    /// Gets the keyspace of a UDT data type.
    ///
    /// Returns an error if the data type is not a UDT.
    pub fn keyspace(&self) -> Result<String> {
        unsafe { get_string(|name, len| cass_data_type_keyspace(self.0, name, len)) }
    }

    /// Sets the keyspace of a UDT data type.
    ///
    /// Returns an error if the data type is not a UDT.
    pub fn set_keyspace(&mut self, keyspace: &str) -> Result<()> {
        unsafe {
            let keyspace_ptr = keyspace.as_ptr() as *const c_char;
            cass_data_type_set_keyspace_n(self.0, keyspace_ptr, keyspace.len()).to_result(())
        }
    }

    /// Gets the class name of a custom data type.
    ///
    /// Returns an error if the data type is not a custom data type.
    pub fn class_name(&self) -> Result<String> {
        unsafe { get_string(|name, len| cass_data_type_class_name(self.0, name, len)) }
    }

    /// Sets the class name of a custom data type.
    ///
    /// Returns an error if the data type is not a custom data type.
    pub fn set_class_name(&mut self, class_name: &str) -> Result<()> {
        unsafe {
            let class_name_ptr = class_name.as_ptr() as *const c_char;
            cass_data_type_set_class_name_n(self.0, class_name_ptr, class_name.len()).to_result(())
        }
    }

    /// Gets the sub-data type count of a UDT (user defined type), tuple
    /// or collection. Returns 0 for other data types.
    pub fn sub_type_count(&self) -> usize {
        unsafe { cass_data_type_sub_type_count(self.0) }
    }

    /// Gets the sub-data type of a UDT (user defined type), tuple or collection at
    /// the specified index.
    ///
    /// Returns `None` if the index is out of range, or the data type has no
    /// sub-types.
    pub fn sub_data_type(&self, index: usize) -> Option<ConstDataType<'_>> {
        unsafe {
            let sub_type = cass_data_type_sub_data_type(self.0, index);
            (!sub_type.is_null()).then(|| ConstDataType::build(sub_type))
        }
    }

    /// Gets the sub-data type of the UDT (user defined type) field with the
    /// specified name.
    ///
    /// Returns `None` if the field does not exist, or the data type is not a UDT.
    pub fn sub_data_type_by_name(&self, name: &str) -> Option<ConstDataType<'_>> {
        unsafe {
            let name_ptr = name.as_ptr() as *const c_char;
            let sub_type = cass_data_type_sub_data_type_by_name_n(self.0, name_ptr, name.len());
            (!sub_type.is_null()).then(|| ConstDataType::build(sub_type))
        }
    }

    /// Gets the name of the UDT (user defined type) field at the specified index.
    ///
    /// Returns an error if the index is out of range, or the data type is not a UDT.
    pub fn sub_type_name(&self, index: usize) -> Result<String> {
        unsafe { get_string(|name, len| cass_data_type_sub_type_name(self.0, index, name, len)) }
    }

    /// Adds a sub-data type to a tuple or collection.
    ///
    /// Returns an error if the data type is not a tuple or collection.
    pub fn add_sub_type(&mut self, sub_data_type: DataType) -> Result<()> {
        unsafe { cass_data_type_add_sub_type(self.0, sub_data_type.0).to_result(()) }
    }

    /// Adds a sub-data type to a UDT (user defined type), with the specified
    /// field name.
    ///
    /// Returns an error if the data type is not a UDT.
    pub fn add_sub_type_by_name(&mut self, name: &str, sub_data_type: DataType) -> Result<()> {
        unsafe {
            let name_ptr = name.as_ptr() as *const c_char;
            cass_data_type_add_sub_type_by_name_n(self.0, name_ptr, name.len(), sub_data_type.0)
                .to_result(())
        }
    }

    /// Adds a sub-data type to a tuple or collection using a value type.
    ///
    /// Returns an error if the data type is not a tuple or collection.
    pub fn add_sub_value_type(&mut self, sub_value_type: ValueType) -> Result<()> {
        unsafe { cass_data_type_add_sub_value_type(self.0, sub_value_type.inner()).to_result(()) }
    }

    /// Adds a sub-data type to a UDT (user defined type) using a value type,
    /// with the specified field name.
    ///
    /// Returns an error if the data type is not a UDT.
    pub fn add_sub_value_type_by_name(&mut self, name: &str, typ: ValueType) -> Result<()> {
        unsafe {
            let name_ptr = name.as_ptr() as *const c_char;
            cass_data_type_add_sub_value_type_by_name_n(self.0, name_ptr, name.len(), typ.inner())
                .to_result(())
        }
    }
}

/// Call a driver getter that returns a string through out-parameters.
unsafe fn get_string(
    get: impl FnOnce(*mut *const c_char, *mut usize) -> CassError_,
) -> Result<String> {
    let mut data = std::ptr::null();
    let mut len = 0;
    get(&mut data, &mut len).to_result(())?;
    Ok(std::str::from_utf8(raw_slice(data as *const u8, len))?.to_owned())
}
