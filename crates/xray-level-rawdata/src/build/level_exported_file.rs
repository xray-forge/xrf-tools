use serde::Serialize;

use crate::build::level_exported_previous::LevelExportedPrevious;

/// Level file written by an export.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelExportedFile {
  pub name: String,
  pub size: usize,
  pub previous: LevelExportedPrevious,
}
