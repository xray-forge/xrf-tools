use serde::Serialize;
use xrf_level_source::UnreadableLevelFile;

/// Annotations drawn over a level map and written beside it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub(crate) struct MapAnnotationsWriteOutcome {
  pub svg: String,
  /// Files of the level whose objects are asked for and not drawn, as they do not read.
  pub unreadable: Vec<UnreadableLevelFile>,
}
