//! Mountable asset sources: the trait a mount reads through, and its loose directory and archive implementations.

mod archive;
mod directory;
mod xray_asset_source;
mod xray_file_stamp;
mod xray_outside_entries;
mod xray_source_kind;

#[cfg(test)]
mod tests;

pub use archive::XrayArchiveSource;
pub(crate) use directory::{XrayDirectorySource, XrayUnlistedSource};
pub use xray_asset_source::{XrayAssetSource, label_from_path};
pub use xray_file_stamp::XrayFileStamp;
pub use xray_outside_entries::XrayOutsideEntries;
pub use xray_source_kind::XraySourceKind;
