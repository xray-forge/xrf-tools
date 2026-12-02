use serde::Serialize;
use xrf_engine_target::XrayEngineResolution;
use xrf_vfs::XrayRoots;
use xrf_visual::{SectorOutline, VisualBounds};

use crate::level::{LevelSource, LevelSunDescription};

/// Open level root shown by the viewer. Data read from other files has its own queries (`describe_start`,
/// `describe_level_map`, `describe_surfaces`, `describe_textures`).
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectedLevelDescription {
  pub source: LevelSource,
  /// Roots the level and its textures resolved in, centred on the level.
  pub roots: XrayRoots,
  /// Engine for engine-dependent behaviour, and what decided it.
  pub engine: XrayEngineResolution,
  /// Compiler version from the header, which decides the chunk layout.
  pub xrlc_version: u16,
  /// Compiler quality from the header.
  pub xrlc_quality: u16,
  /// Declared visuals, including hierarchy inner nodes.
  pub visuals: u32,
  /// Visuals that draw themselves, the hierarchy leaves.
  pub drawables: u32,
  /// Shader table entries, each a shader and its textures.
  pub shader_entries: u32,
  /// Portals joining sectors.
  pub portals: u32,
  /// Placed lights, the sun included.
  pub lights: u32,
  /// Sun light the baked occlusion was computed for, if the level names one.
  pub sun: Option<LevelSunDescription>,
  /// Sector outlines from the visuals.
  pub sectors: Vec<SectorOutline>,
  /// Combined sector bounds, used to frame the camera.
  pub bounds: Option<VisualBounds>,
}
