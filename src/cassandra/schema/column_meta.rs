use crate::cassandra::data_type::ConstDataType;

use crate::cassandra::iterator::FieldIterator;
use crate::cassandra::util::{raw_slice, Protected, ProtectedInner};
use crate::cassandra::value::Value;
use crate::cassandra_sys::cass_column_meta_data_type;
use crate::cassandra_sys::cass_column_meta_field_by_name_n;
use crate::cassandra_sys::cass_column_meta_name;
use crate::cassandra_sys::cass_column_meta_type;
use crate::cassandra_sys::cass_iterator_fields_from_column_meta;
use crate::cassandra_sys::CassColumnMeta as _CassColumnMeta;
use crate::cassandra_sys::CassColumnType_;

use std::marker::PhantomData;
use std::os::raw::c_char;
use std::str;

/// The kind of a column in a table.
#[derive(Debug, Eq, PartialEq, Copy, Clone, Hash)]
#[allow(missing_docs)] // Meanings are defined in CQL documentation.
#[allow(non_camel_case_types)] // Names are traditional.
#[non_exhaustive]
pub enum ColumnType {
    REGULAR,
    PARTITION_KEY,
    CLUSTERING_KEY,
    STATIC,
    COMPACT_VALUE,
    /// A column type that this version of the crate does not know. It holds the
    /// raw driver value.
    UNRECOGNIZED(u32),
}

enhance_nullary_enum!(ColumnType, CassColumnType_, {
    (REGULAR, CASS_COLUMN_TYPE_REGULAR, "REGULAR"),
    (PARTITION_KEY, CASS_COLUMN_TYPE_PARTITION_KEY, "PARTITION_KEY"),
    (CLUSTERING_KEY, CASS_COLUMN_TYPE_CLUSTERING_KEY, "CLUSTERING_KEY"),
    (STATIC, CASS_COLUMN_TYPE_STATIC, "STATIC"),
    (COMPACT_VALUE, CASS_COLUMN_TYPE_COMPACT_VALUE, "COMPACT_VALUE"),
}, unrecognized => UNRECOGNIZED);

/// Column metadata
//
// Borrowed immutably.
#[derive(Debug)]
pub struct ColumnMeta<'a>(*const _CassColumnMeta, PhantomData<&'a _CassColumnMeta>);

impl ProtectedInner<*const _CassColumnMeta> for ColumnMeta<'_> {
    fn inner(&self) -> *const _CassColumnMeta {
        self.0
    }
}

impl Protected<*const _CassColumnMeta> for ColumnMeta<'_> {
    fn build(inner: *const _CassColumnMeta) -> Self {
        if inner.is_null() {
            panic!("Unexpected null pointer")
        };
        ColumnMeta(inner, PhantomData)
    }
}

impl<'a> ColumnMeta<'a> {
    /// returns an iterator over the fields of this column
    pub fn field_iter(&self) -> FieldIterator<'a> {
        unsafe { FieldIterator::build(cass_iterator_fields_from_column_meta(self.0)) }
    }

    /// Gets the name of the column.
    pub fn name(&self) -> String {
        let mut name = std::ptr::null();
        let mut name_length = 0;
        unsafe {
            cass_column_meta_name(self.0, &mut name, &mut name_length);
            let slice = raw_slice(name as *const u8, name_length);
            str::from_utf8(slice).expect("must be utf8").to_owned()
        }
    }

    /// Gets the type of the column.
    pub fn get_type(&self) -> ColumnType {
        unsafe { ColumnType::build(cass_column_meta_type(self.0)) }
    }

    /// Gets the data type of the column.
    pub fn data_type(&self) -> ConstDataType<'a> {
        unsafe { ConstDataType::build(cass_column_meta_data_type(self.0)) }
    }

    /// Gets a metadata field for the provided name. Metadata fields allow direct
    /// access to the column data found in the underlying "columns" metadata table.
    pub fn field_by_name(&self, name: &str) -> Option<Value<'a>> {
        unsafe {
            let name_ptr = name.as_ptr() as *const c_char;
            let field = cass_column_meta_field_by_name_n(self.0, name_ptr, name.len());
            if field.is_null() {
                None
            } else {
                Some(Value::build(field))
            }
        }
    }
}
