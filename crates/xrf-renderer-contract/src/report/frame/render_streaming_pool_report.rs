use serde::{Deserialize, Serialize};

/// What one of the renderer's streaming pools holds (`RenderStreamingPools`), as a texture streaming pool's stats tell
/// it: its size, all it holds, and of that what no level uses any more, kept for a level asked again.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderStreamingPoolReport {
  /// Bytes it may hold, as set or sized from the driver's budget.
  pub size: u64,
  /// Bytes it holds, in use and released.
  pub held: u64,
  /// Bytes of what it holds that no level uses: the textures no scene samples, the sectors of the scenes the world
  /// released.
  pub released: u64,
}
