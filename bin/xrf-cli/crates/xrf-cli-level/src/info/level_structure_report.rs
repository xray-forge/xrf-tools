use serde::Serialize;
use xray_level::{LevelFile, LevelSector};

/// Counts of the level's sectors, portals and lights.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LevelStructureReport {
  sectors: usize,
  portals: usize,
  /// Number of portals named by sectors, which is twice `portals` when every portal joins two sectors.
  sector_portal_references: usize,
  lights: usize,
  /// Whether the compiler wrote the directional light the loader keeps as the sun.
  has_sun: bool,
}

impl LevelStructureReport {
  pub(crate) fn of(level: &LevelFile) -> Self {
    let sectors: &[LevelSector] = level.get_sectors();

    Self {
      has_sun: level.lights.as_ref().is_some_and(|chunk| chunk.get_sun().is_some()),
      lights: level.lights.as_ref().map_or(0, |chunk| chunk.lights.len()),
      portals: level.get_portals().len(),
      sector_portal_references: sectors.iter().map(|sector| sector.portals.len()).sum(),
      sectors: sectors.len(),
    }
  }
}
