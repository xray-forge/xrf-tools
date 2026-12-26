//! Configuration of a patch run and the files it is read from.

mod archive_patch_config;
mod archive_patch_config_json;
mod archive_patch_config_ltx;
mod archive_patch_scope;

pub use archive_patch_config::ArchivePatchConfig;
pub use archive_patch_config_json::ArchivePatchConfigJson;
pub(crate) use archive_patch_scope::ArchivePatchScope;
