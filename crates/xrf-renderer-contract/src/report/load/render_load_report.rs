use serde::{Deserialize, Serialize};

use crate::report::load::render_load_durations::RenderLoadDurations;

/// How far a viewport's level has been read and put on the GPU, sent as `RenderViewportEvent::Load` for the level drawn
/// and answered to a caller polling `describe_load` for the level last asked for.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderLoadReport {
  /// The scene it reports on, as showing the level named it.
  pub scene: u32,
  /// Sectors resident on the GPU.
  pub sectors: u32,
  /// Sectors the level has.
  pub sectors_total: u32,
  /// Bytes of the sectors resident, packed.
  pub bytes: u64,
  /// Models of the level's objects read or given up on.
  pub models: u32,
  /// Models the level's objects stand as, none before its spawn is read.
  pub models_total: u32,
  /// Textures uploaded or given up on.
  pub textures: u32,
  /// Textures the level samples: its scene's, its lights' projectors and its particles'. It grows as they are read.
  pub textures_total: u32,
  /// Bytes on the GPU of the textures it samples that are uploaded, one sampled by several levels counted in each.
  pub texture_bytes: u64,
  /// Whether everything is resident, so the level draws as it will: every sector taken in, the spawn, grass, lights and
  /// particles read, every skeleton asked for read, every acceleration structure built, and every texture settled.
  pub is_ready: bool,
  /// How long each part took to finish, timed from when the level began opening.
  pub durations: RenderLoadDurations,
}
