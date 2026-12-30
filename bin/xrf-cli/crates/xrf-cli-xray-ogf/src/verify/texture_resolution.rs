use std::path::PathBuf;

use xrf_dds::DdsMetadata;

/// Outcome of resolving and reading one texture reference.
pub(crate) enum TextureResolution {
  /// Visual under no directory that looks like an X-Ray root.
  NoRoot,
  /// Reference held by none of the searched roots, which `sources` lists in order.
  Missing { sources: Vec<String> },
  /// Texture whose DDS header was read.
  Resolved {
    search_path: String,
    format: String,
    metadata: DdsMetadata,
  },
  /// Texture found inside an archive, so its header was not read and its format is unknown.
  Located { search_path: String },
  /// Texture whose DDS header could not be read or parsed.
  Unreadable { path: PathBuf, reason: String },
  /// Root of the visual that could not be searched, so none of its references were looked up.
  RootUnreadable { root: PathBuf, reason: String },
  /// Reference refused by the search as no path the engine could resolve.
  Rejected { reason: String },
}
