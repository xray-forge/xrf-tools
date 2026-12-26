//! Typed records read from and written to a config, a section or a whole file at a time.
//!
//! [`LtxRead`] reads from a [`crate::Ltx`], and [`LtxRecordReader`] streams a file's sections as it parses.
//! [`LtxWrite`] writes into a [`crate::Ltx`], and [`LtxRecordWriter`] writes a file's text directly.

pub(crate) mod directory_import_export;
pub(crate) mod ltx_field_index;
pub(crate) mod ltx_import_export;
pub(crate) mod read;
pub(crate) mod write;

pub use crate::binding::directory_import_export::DirectoryImportExport;
pub(crate) use crate::binding::ltx_field_index::LtxFieldIndex;
pub use crate::binding::ltx_import_export::{LtxImportExport, META_TYPE_FIELD};
pub use crate::binding::read::{LtxRead, LtxRecord, LtxRecordReader, LtxSectionRead};
pub use crate::binding::write::{LtxRecordSection, LtxRecordWriter, LtxSectionWrite, LtxWrite};
