use serde::Serialize;

use crate::data::sector::sector_surface::SectorSurface;
use crate::data::visual::bounds::visual_bounds::VisualBounds;
use crate::data::visual::geometry::visual_draw_range::VisualDrawRange;

/// One draw of a sector's baked geometry: an index range and its surface.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SectorSection {
  pub surface: SectorSurface,
  /// Drawables in this section, as indices into the level's visuals.
  pub drawables: Vec<u32>,
  pub draw: VisualDrawRange,
  /// Extent of the section's vertices, for culling; absent when it reaches none.
  pub bounds: Option<VisualBounds>,
}
