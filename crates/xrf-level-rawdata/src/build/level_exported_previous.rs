use serde::Serialize;

/// State of a file before
/// [`LevelSceneExporter::write_to_directory`](crate::parts::LevelSceneExporter::write_to_directory) wrote it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum LevelExportedPrevious {
  /// The directory had no such file.
  New,
  /// The directory had the same bytes.
  Same,
  /// The directory had other bytes, now replaced.
  Changed,
}
