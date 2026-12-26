use serde::Serialize;

/// Variant of a hud motion alias, resolved against the hands.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HudMotion {
  /// Motion of the hands.
  pub motion: String,
  /// Motion of the weapon model. Presentation plays `idle` where the model lacks it.
  pub item_motion: String,
  pub speed: f32,
  /// Milliseconds after which a state playing it ends, with the early end taken off. `None` for a motion that loops.
  pub duration: Option<u32>,
  /// Name of each mark interval, and the millisecond it opens at.
  pub marks: Vec<(String, u32)>,
}

impl HudMotion {
  /// Milliseconds taken for an alias without variants, as X-Ray's `player_hud::motion_length` returns.
  pub const MISSING_DURATION: u32 = 100;
}
