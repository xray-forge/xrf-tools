use std::path::{Path, PathBuf};

use serde::Deserialize;
use xrf_editor_core::TauriResult;
use xrf_fs::StagedFile;
use xrf_image::ImageFileReader;
use xrf_level_map_renderer::{AnnotationCanvas, LevelAnnotations};
use xrf_level_presentation::LevelObjectKind;
use xrf_level_source::LevelMapArea;

use crate::viewer::export::map::MapAnnotationsWriteOutcome;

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

impl MapAnnotationsWriteRequest {
  /// Draws `annotations` at the size of the map, writes the SVG to `target` and returns it with the files it lacks.
  ///
  /// # Errors
  ///
  /// Returns an error when the map's size cannot be read, or the SVG cannot be written.
  pub(crate) fn write(&self, annotations: &LevelAnnotations, target: &Path) -> TauriResult<MapAnnotationsWriteOutcome> {
    let (width, height): (u32, u32) = ImageFileReader::read_size(&self.path)
      .map_err(|error| format!("Failed to read map '{}': {error}", self.path.display()))?;
    let svg: String = AnnotationCanvas {
      area: self.area,
      width,
      height,
      kinds: self.kinds.clone(),
      is_labelled: self.is_labelled,
    }
    .draw(annotations);

    StagedFile::write(target, svg.as_bytes())
      .map_err(|error| format!("Failed to write annotations '{}': {error}", target.display()))?;

    Ok(MapAnnotationsWriteOutcome {
      svg,
      unreadable: annotations.list_unreadable(&self.kinds),
    })
  }
}
