use std::path::PathBuf;

use serde::Deserialize;
use xrf_level_presentation::LevelObjectKind;
use xrf_level_source::LevelMapArea;

/// Request to draw annotations over a level map's PNG at `path` and write them beside it as an SVG.
///
/// `area` is the ground the map covers, `kinds` the object kinds drawn, and `is_labelled` names every object.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MapAnnotationsWriteRequest {
  pub path: PathBuf,
  pub area: LevelMapArea,
  pub kinds: Vec<LevelObjectKind>,
  pub is_labelled: bool,
}
