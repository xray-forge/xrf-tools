use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use xrf_cache::AppCache;
use xrf_directories::DataCache;
use xrf_editor_core::directories::EditorDirectories;
use xrf_renderer_host::RENDERER_CACHE_CLIENT;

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
  /// What a tool keeps for its user in a directory of its own (the level viewer's screenshots, sequences and views),
  /// which the application never removes.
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
  /// (`AppCache::is_own_file`), which holds nothing and would read as their last use. The game's caches, which share
  /// the directory, are among the other caches.
  pub(crate) fn of(relative: &Path) -> Option<Self> {
    if let Some((cache, within)) = DataCache::find(relative) {
      return match (cache, Self::split(within).as_slice()) {
        (_, [name]) if AppCache::is_own_file(name) => None,
        (DataCache::Editor, [RENDERER_CACHE_CLIENT, _, ..]) => Some(Self::RendererCache),
        _ => Some(Self::OtherCaches),
      };
    }

    Some(match Self::split(relative).as_slice() {
      [EditorDirectories::LOGS_DIRECTORY, _, ..] => Self::Logs,
      [EditorDirectories::PREFERENCES_FILE] => Self::Preferences,
      [_, _, ..] => Self::SavedFiles,
      _ => Self::Other,
    })
  }

  /// The directory within the application's data directory a kind may be cleared by removing, where it may be: only the
  /// renderer's cache, which it rebuilds as it starts.
  pub(crate) fn get_clearable_directory(self) -> Option<PathBuf> {
    match self {
      Self::RendererCache => Some(DataCache::Editor.get_path().join(RENDERER_CACHE_CLIENT)),
      _ => None,
    }
  }

  /// Splits `path` into its named parts.
  fn split(path: &Path) -> Vec<&str> {
    path
      .components()
      .filter_map(|component| match component {
        Component::Normal(part) => part.to_str(),
        _ => None,
      })
      .collect()
  }
}
