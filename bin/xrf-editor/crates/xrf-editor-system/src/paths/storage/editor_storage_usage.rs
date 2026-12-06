use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;

use crate::paths::storage::editor_storage_kind::EditorStorageKind;

/// How much of one kind the application keeps, and when it last wrote or used any of it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EditorStorageArea {
  pub kind: EditorStorageKind,
  pub bytes: u64,
  pub files: u64,
  /// Milliseconds since the Unix epoch at the newest of its files' modification times, which a cache moves on as it is
  /// read (`AppCacheStore::read`); none where it holds nothing.
  pub last_used: Option<u64>,
}

/// What the application keeps in its own data directory, measured file by file: where that is, and how much of each
/// kind, every kind listed whether it holds anything or not.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EditorStorageUsage {
  pub root: String,
  pub bytes: u64,
  pub areas: Vec<EditorStorageArea>,
}

impl EditorStorageUsage {
  /// Measures every file under `root`, the application's data directory; one that cannot be read counts nothing.
  pub(crate) fn measure(root: &Path) -> Self {
    let mut areas: Vec<EditorStorageArea> = EditorStorageKind::ALL
      .map(|kind| EditorStorageArea {
        kind,
        bytes: 0,
        files: 0,
        last_used: None,
      })
      .to_vec();
    let mut pending: Vec<PathBuf> = vec![root.to_path_buf()];

    while let Some(directory) = pending.pop() {
      let Ok(entries) = fs::read_dir(&directory) else {
        continue;
      };

      for entry in entries.flatten() {
        let Ok(metadata) = entry.metadata() else {
          continue;
        };

        if metadata.is_dir() {
          pending.push(entry.path());

          continue;
        }

        let path: PathBuf = entry.path();
        let Some(kind) = EditorStorageKind::of(path.strip_prefix(root).unwrap_or(&path)) else {
          continue;
        };
        let modified: Option<u64> = metadata.modified().ok().and_then(Self::get_milliseconds);

        if let Some(area) = areas.iter_mut().find(|area| area.kind == kind) {
          area.bytes += metadata.len();
          area.files += 1;
          area.last_used = area.last_used.max(modified);
        }
      }
    }

    Self {
      root: root.to_string_lossy().into_owned(),
      bytes: areas.iter().map(|area| area.bytes).sum(),
      areas,
    }
  }

  fn get_milliseconds(time: SystemTime) -> Option<u64> {
    time
      .duration_since(UNIX_EPOCH)
      .ok()
      .and_then(|since| u64::try_from(since.as_millis()).ok())
  }
}
