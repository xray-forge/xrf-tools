//! How a typed record is read out of a config and written back into one, a section or a whole file at a time.
//!
//! A record reads through [`LtxRead`] from an [`crate::Ltx`] or, section by section as a file parses, through
//! [`LtxRecordReader`]. It writes through [`LtxWrite`] into an [`crate::Ltx`] or, straight to a file's text, through
//! [`LtxRecordWriter`].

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
