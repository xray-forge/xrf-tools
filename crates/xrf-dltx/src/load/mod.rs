//! Loading of a config tree: every statement is recorded, and none is resolved until all files are read.
//!
//! [`crate::resolve`] resolves the recorded statements.

pub(crate) mod dltx_item;
pub(crate) mod dltx_load_result;
pub(crate) mod dltx_loader;
pub(crate) mod dltx_source_path;
