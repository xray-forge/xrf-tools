use std::path::PathBuf;

use serde::Serialize;
use xrf_vfs::{XrayAssetSource, XraySearchedSource, XraySourceKind};

use crate::browse::report::ArchiveResolutionVolume;

/// One source the open subject searches.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveResolutionSource {
  /// Root of a loose tree, or the directory that holds a volume set.
  pub path: PathBuf,
  /// Name of the directory or volume set.
  pub label: String,
  /// Whether the source is a loose tree or a set of volumes.
  pub kind: XraySourceKind,
  /// Origin in the mount plan: an `fsgame.ltx` alias such as `$game_data$`, or `root` or `volumes` for a path named
  /// directly. Absent when no plan named the source.
  pub origin: Option<String>,
  /// Opened root that led to this source.
  pub search_path: String,
  /// Logical path the source mounts at; empty for a complete root.
  pub base: String,
  /// Number of engine paths in the source, before a source ahead of it overrides any.
  pub entries: usize,
  /// Volumes merged into this source, in lookup order; empty for a loose tree.
  pub volumes: Vec<ArchiveResolutionVolume>,
}

impl From<XraySearchedSource<'_>> for ArchiveResolutionSource {
  fn from(source: XraySearchedSource<'_>) -> Self {
    let mounted: &dyn XrayAssetSource = source.mount.get_source();

    Self {
      base: source.mount.get_base().to_string(),
      entries: mounted.count_entries(),
      kind: mounted.get_kind(),
      label: mounted.get_label().to_string(),
      origin: source.mount.get_origin().map(str::to_string),
      path: mounted.get_root_path().to_path_buf(),
      search_path: source.search_path.to_string(),
      // Reversed, because the later volume of a merge wins a lookup and is listed first.
      volumes: mounted.list_volumes().iter().rev().map(Into::into).collect(),
    }
  }
}
