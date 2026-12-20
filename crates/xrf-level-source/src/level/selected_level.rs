use std::sync::Arc;

use xrf_cache::DerivedDataCache;
use xrf_engine_target::XrayEngineResolution;
use xrf_level::{LevelFile, LevelSector, LevelVisualsChunk};
use xrf_ltx::LtxDialect;
use xrf_vfs::XrayRoots;
use xrf_visual::SectorOutline;

use crate::level::{LevelSource, LevelSunDescription, SelectedLevelDescription};

/// Open level: its address and `level` bundle, reused by later reads. Data from other files is kept as session parts
/// (`crate::parts`), so a change to one of them updates only that part.
pub struct SelectedLevel {
  pub source: LevelSource,
  /// Roots the level was opened in, reused by later reads.
  pub roots: XrayRoots,
  /// Config resolution rules requested at open.
  pub dialect: Arc<dyn LtxDialect>,
  /// Engine the configs are read as, and what decided it.
  pub engine: XrayEngineResolution,
  pub level: LevelFile,
  pub visuals: LevelVisualsChunk,
  /// Sector outlines from the visuals, so a viewer can plan streaming before reading geometry.
  pub outlines: Vec<SectorOutline>,
  /// Where data derived from the level's files is kept between runs, named by those files' content; with none, it is
  /// derived again on each open.
  pub derived_data: Option<Arc<dyn DerivedDataCache>>,
}

impl SelectedLevel {
  /// Describes the open level root without reading anything; its parts have their own queries.
  pub fn describe(&self) -> SelectedLevelDescription {
    let level: &LevelFile = &self.level;

    SelectedLevelDescription {
      bounds: SectorOutline::merge_bounds(&self.outlines),
      drawables: self.visuals.count_drawable() as u32,
      engine: self.engine.clone(),
      sun: LevelSunDescription::of(level.lights.as_ref().and_then(|it| it.get_sun())),
      lights: level.lights.as_ref().map_or(0, |it| it.lights.len()) as u32,
      portals: level.get_portals().len() as u32,
      roots: self.roots.clone(),
      sectors: self.outlines.clone(),
      shader_entries: level.shaders.as_ref().map_or(0, |it| it.entries.len()) as u32,
      source: self.source.clone(),
      visuals: self.visuals.visuals.len() as u32,
      xrlc_quality: level.header.xrlc_quality,
      xrlc_version: level.header.xrlc_version,
    }
  }

  /// Returns the level's sectors, the source of the outlines.
  pub fn get_sectors(&self) -> &[LevelSector] {
    self.level.get_sectors()
  }
}
