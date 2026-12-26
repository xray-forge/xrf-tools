use serde::{Deserialize, Serialize};

use crate::report::load::render_load_durations::RenderLoadDurations;

/// Loading progress of a viewport's level.
///
/// It is sent as `RenderViewportEvent::Load` for the level drawn, and returned by `describe_load` for the level last
/// requested.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderLoadReport {
  /// Id of the scene, as returned when the level was shown.
  pub scene: u32,
  /// Sectors resident on the GPU.
  pub sectors: u32,
  /// Total sectors of the level.
  pub sectors_total: u32,
  /// Packed size of the resident sectors, in bytes.
  pub bytes: u64,
  /// Models of the level's objects that were read or failed.
  pub models: u32,
  /// Total models of the level's objects, 0 until its spawn is read.
  pub models_total: u32,
  /// Textures that were uploaded or failed.
  pub textures: u32,
  /// Total textures that the level samples, including light projectors and particles; it grows as they are read.
  pub textures_total: u32,
  /// GPU size of the level's uploaded textures in bytes; a texture shared by several levels counts in each.
  pub texture_bytes: u64,
  /// Whether everything is resident, so the level looks final.
  ///
  /// This needs every sector, the spawn, grass, lights, particles, skeletons, acceleration structures and textures.
  pub is_ready: bool,
  /// Time each part took to load, from when the level began opening.
  pub durations: RenderLoadDurations,
}
