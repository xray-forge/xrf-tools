use serde::Serialize;
use xray_level::{LevelSectorComposition, LevelVisual, LevelVisualsChunk};

use crate::data::visual::bounds::visual_bounds::VisualBounds;
use crate::pack::visual_conversion::convert_declared_bounds;

/// Identity and extent of one sector, taken from its visual headers without reading geometry.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SectorOutline {
  /// Index of the sector in the sectors chunk.
  pub sector: u32,
  /// Root visual of the sector.
  pub root: u32,
  /// Number of drawables the root reaches.
  pub drawables: u32,
  /// Declared extent of the sector; absent when it reaches no drawable.
  pub bounds: Option<VisualBounds>,
}

impl SectorOutline {
  /// Walks one sector and merges the extents its drawables declare.
  pub fn of(visuals: &LevelVisualsChunk, sector: u32, root: u32) -> Self {
    let composition: LevelSectorComposition = LevelSectorComposition::of(visuals, root);

    Self {
      bounds: composition
        .drawables
        .iter()
        .filter_map(|drawable| visuals.visuals.get(*drawable as usize))
        .map(Self::declared_bounds)
        .reduce(VisualBounds::merge),
      drawables: composition.drawables.len() as u32,
      root,
      sector,
    }
  }

  /// Returns the merged extent of all sectors, which is the level's, or `None` when none declares one.
  pub fn merge_bounds(outlines: &[Self]) -> Option<VisualBounds> {
    outlines
      .iter()
      .filter_map(|outline| outline.bounds.clone())
      .reduce(VisualBounds::merge)
  }

  fn declared_bounds(visual: &LevelVisual) -> VisualBounds {
    convert_declared_bounds(&visual.header.bounding_box, &visual.header.bounding_sphere)
  }
}
