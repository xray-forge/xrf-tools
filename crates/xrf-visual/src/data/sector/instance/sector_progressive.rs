use serde::Serialize;

use crate::data::visual::geometry::visual_draw_range::VisualDrawRange;

/// Detail bands of a progressive mesh: a few of the engine's slide windows, one of which each instance draws.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SectorProgressive {
  /// Number of windows in the engine's table, from which an instance's detail picks one (`FTreeVisual_PM::Render`).
  pub windows: u32,
  /// Index range of each band, finest first.
  ///
  /// Band `b` is window `floor(b * windows / bands)`, so an instance is never drawn coarser than the engine draws it.
  pub bands: Vec<VisualDrawRange>,
}

impl SectorProgressive {
  /// Highest number of bands. Each is a separate draw, and more bands would differ by only a few triangles.
  pub const MAX_BANDS: u32 = 4;

  /// Returns the window that `band` of `bands` draws.
  pub const fn get_band_window(band: u32, bands: u32, windows: u32) -> u32 {
    band * windows / bands
  }
}
