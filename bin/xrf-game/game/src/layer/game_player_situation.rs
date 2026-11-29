use std::time::Instant;

use crate::view::game_viewpoint::GameViewpoint;

/// What the player's input reads of play as it takes an event or moves on: what the view follows, whether the loop is
/// held (paused or stepping), how far the mouse turns a view, and the instant.
pub(crate) struct GamePlayerSituation<'a> {
  pub viewpoint: &'a GameViewpoint,
  /// Whether the running game's loop is held, paused or stepping; not while none runs.
  pub is_held: bool,
  /// Radians a mouse count turns a view: the input settings'.
  pub sensitivity: f32,
  pub now: Instant,
}
