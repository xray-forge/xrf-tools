use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use xrf_cache::AppCache;
use xrf_editor_core::directories::EditorDirectories;
use xrf_renderer_host::DiskCacheStore;

/// What a file the application keeps of its own is for, by where it lies in its data directory.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum EditorStorageKind {
  /// What the renderer rebuilds when it is gone: the driver's compiled pipelines.
  RendererCache,
  /// Every other cache rebuilt from nothing.
  OtherCaches,
  /// This run's log and the last run's.
  Logs,
  /// The backend's preferences.
  Preferences,
  /// What a tool keeps for its user in a folder of its own (the level viewer's screenshots, sequences and views), which
  /// the application never removes.
  SavedFiles,
  /// Anything else kept there.
  Other,
}

impl EditorStorageKind {
  /// Every kind, in the order a listing shows them.
  pub(crate) const ALL: [Self; 6] = [
    Self::RendererCache,
    Self::OtherCaches,
    Self::Logs,
    Self::Preferences,
    Self::SavedFiles,
    Self::Other,
  ];

  /// The kind of a file at `relative` within the application's data directory; none for the caches' own bookkeeping
  /// (`AppCache::is_own_file`), which holds nothing and would read as their last use.
  pub(crate) fn of(relative: &Path) -> Option<Self> {
    let parts: Vec<&str> = relative
      .components()
      .filter_map(|component| match component {
        Component::Normal(part) => part.to_str(),
        _ => None,
      })
      .collect();

    Some(match parts.as_slice() {
      [EditorDirectories::CACHE_DIRECTORY, name] if AppCache::is_own_file(name) => return None,
      [EditorDirectories::CACHE_DIRECTORY, DiskCacheStore::CLIENT, _, ..] => Self::RendererCache,
      [EditorDirectories::CACHE_DIRECTORY, _, ..] => Self::OtherCaches,
      [EditorDirectories::LOGS_DIRECTORY, _, ..] => Self::Logs,
      [EditorDirectories::PREFERENCES_FILE] => Self::Preferences,
      [_, _, ..] => Self::SavedFiles,
      _ => Self::Other,
    })
  }

  /// The folder within the application's data directory a kind may be cleared by removing, where it may be: only the
  /// renderer's cache, which it rebuilds as it starts.
  pub(crate) fn get_clearable_folder(self) -> Option<PathBuf> {
    match self {
      Self::RendererCache => Some(
        [EditorDirectories::CACHE_DIRECTORY, DiskCacheStore::CLIENT]
          .iter()
          .collect(),
      ),
      _ => None,
    }
  }
}
