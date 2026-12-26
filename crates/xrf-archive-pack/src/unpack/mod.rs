//! Extraction of a volume set or a mounted world into a directory.
//!
//! - [`tree`] writes the selected entries below a destination root.
//! - [`result`] holds what an unpack or an extraction reports.

mod archive_extract_options;
mod archive_unpacker;
mod result;
mod tree;
mod xray_world_extractor;

#[cfg(test)]
mod tests;

pub use archive_extract_options::ArchiveExtractOptions;
pub use archive_unpacker::ArchiveUnpacker;
pub use result::{ArchiveExtractDirectoryResult, ArchiveExtractResult, ArchiveUnpackResult};
pub(crate) use tree::{TreeEntry, TreeWriteSummary, TreeWriter};
pub use xray_world_extractor::XrayWorldExtractor;
