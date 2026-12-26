use serde::Serialize;

/// One variant of a hud motion alias, resolved against the hands: what the hands and the weapon model play, at what
/// rate, and when a weapon state playing it ends.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HudMotion {
  /// The hands' motion.
  pub motion: String,
  /// The weapon model's motion (`idle` where its model has none of the name, which only presentation can tell).
  pub item_motion: String,
  pub speed: f32,
  /// Milliseconds from its start a state playing it ends at, its early end taken off; `None` for a motion that loops
  /// and never ends a state.
  pub duration: Option<u32>,
  /// Each mark interval by name and the millisecond from its start it opens at.
  pub marks: Vec<(String, u32)>,
}

impl HudMotion {
  /// Milliseconds a missing motion stands for, as `player_hud::motion_length` answers an alias with no variant.
  pub const MISSING_DURATION: u32 = 100;
}
