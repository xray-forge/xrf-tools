use std::time::Instant;

use crate::host::world::feedback::render_content_kind::RenderContentKind;

/// Progress of the world in streaming a level into its scene, a part of the level's load report.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RenderStreamingProgress {
  /// Time the world began opening the level.
  pub started: Option<Instant>,
  /// Sectors posted to the scene, which may not have taken them all in yet, and the level's total.
  pub sectors: u32,
  pub sectors_total: u32,
  /// Models posted to the scene or failed, and the number requested so far; reading the spawn requests all of them.
  pub models: u32,
  pub models_total: u32,
  /// Kinds of content still to be sent, or sent again, each listed from the first frame it is due until it was sent or
  /// failed.
  ///
  /// The scene is not ready before the list is empty. It waits for no kind that was never listed.
  pub pending: Vec<RenderContentKind>,
  /// Size of the posted sector packs, in bytes.
  pub bytes: u64,
  /// Skeletons still being read; until they arrive their objects stand in the bind pose and the level is not ready.
  pub skeletons: u32,
}
