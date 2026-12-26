use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use xrf_cache::AppCache;
use xrf_directories::DataCache;
use xrf_editor_core::directories::EditorDirectories;
use xrf_renderer_host::RENDERER_CACHE_CLIENT;

/// Purpose of a file in the application's data directory, decided by its location.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum EditorStorageKind {
  /// Renderer's compiled pipelines, which it rebuilds when missing.
  RendererCache,
  /// Every other cache that can be rebuilt.
  OtherCaches,
  /// Logs of the last runs.
  Logs,
  /// Backend's preferences.
  Preferences,
  /// Files a tool saves for the user in a separate directory, such as the level viewer's screenshots, sequences and
  /// views. The application never removes them.
  SavedFiles,
  /// Any other file.
  Other,
}

impl EditorStorageKind {
  /// Every kind, in listing order.
  pub(crate) const ALL: [Self; 6] = [
    Self::RendererCache,
    Self::OtherCaches,
    Self::Logs,
    Self::Preferences,
    Self::SavedFiles,
    Self::Other,
  ];

  /// Returns the kind of the file at `relative` within the application's data directory.
  ///
  /// The caches' bookkeeping files (`AppCache::is_own_file`) return `None`, because they would count as the caches'
  /// last use. The game's caches share the directory and count as other caches.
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

  /// Returns the directory to delete to clear this kind, relative to the application's data directory. Only the
  /// renderer's cache has one.
  pub(crate) fn get_clearable_directory(self) -> Option<PathBuf> {
    match self {
      Self::RendererCache => Some(DataCache::Editor.get_path().join(RENDERER_CACHE_CLIENT)),
      _ => None,
    }
  }

  /// Splits `path` into its named parts, skipping any that are not Unicode.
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
