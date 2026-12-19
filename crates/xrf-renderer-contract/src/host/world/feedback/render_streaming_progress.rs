use std::time::Instant;

use crate::host::level::part::level_parts::LevelParts;

/// How far the world has streamed a level into its scene, which its load report is made from with what the renderer
/// knows of its textures.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RenderStreamingProgress {
  /// When the world began opening the level, which its load is timed from.
  pub started: Option<Instant>,
  /// Sectors posted to the scene, out of the level's total; the scene may not have taken them all in yet.
  pub sectors: u32,
  pub sectors_total: u32,
  /// Models of the level's objects posted to the scene or failed, out of those asked for so far: every one the spawn
  /// names once it is read.
  pub models: u32,
  pub models_total: u32,
  /// Finished parts: all sectors posted or failed, the spawn streamed, and each part read, whatever the result.
  pub done: LevelParts,
  /// Bytes of posted sector packs.
  pub bytes: u64,
  /// Skeletons the level's objects asked for still being read; each such object stands in its bind pose meanwhile, so
  /// the level is not ready until they are in.
  pub skeletons: u32,
}
