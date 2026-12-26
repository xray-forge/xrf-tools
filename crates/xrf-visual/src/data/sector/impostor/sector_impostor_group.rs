use serde::Serialize;

use crate::data::sector::sector_surface::SectorSurface;

/// Run of a sector's impostors that share a surface.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SectorImpostorGroup {
  pub surface: SectorSurface,
  /// First impostor of the run.
  pub start: u32,
  pub count: u32,
}
