//! Files in the application's data directory by kind, and clearing those it can rebuild.

mod editor_storage_area;
mod editor_storage_kind;
mod editor_storage_usage;

pub(crate) use editor_storage_kind::EditorStorageKind;
pub(crate) use editor_storage_usage::EditorStorageUsage;
