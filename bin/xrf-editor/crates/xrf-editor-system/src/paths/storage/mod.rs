//! What the application keeps in its own data directory, by kind, and clearing what may be rebuilt.

mod editor_storage_kind;
mod editor_storage_usage;

pub(crate) use editor_storage_kind::EditorStorageKind;
pub(crate) use editor_storage_usage::EditorStorageUsage;
