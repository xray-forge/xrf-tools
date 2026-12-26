use std::path::PathBuf;

use serde::Deserialize;

use crate::viewer::export::map::{MapExportAnnotations, MapExportFormat};

/// Request to export a level map capture in another format or size.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MapExportRequest {
  /// PNG of the capture in the screenshots directory, with coverage in alpha.
  pub path: PathBuf,
  pub target: PathBuf,
  pub format: MapExportFormat,
  /// Longer side in pixels, limited to the capture's; the shorter keeps the capture's aspect.
  pub long_side: u32,
  /// Colour the map is laid over, making it opaque; absent to keep the coverage in alpha.
  pub backdrop: Option<[u8; 3]>,
  /// Use of the annotations; absent for the map alone.
  pub annotations: Option<MapExportAnnotations>,
}
