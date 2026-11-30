use std::time::Instant;

use crate::layer::game_player_taken::GamePlayerTaken;
use crate::view::game_viewpoint::GameViewpoint;

/// What the player's input reads of play as it takes an event or moves on: what the view follows, whether the loop is
/// held (paused or stepping) or replays a recording, what the loop took by its latest frame, how far the mouse turns a
/// view, and the instant.
pub(crate) struct GamePlayerSituation<'a> {
  /// What the view follows, the actor or a free camera, and the actor's look.
  pub viewpoint: &'a GameViewpoint,
  /// Whether the running game's loop is held, paused or stepping; not while none runs.
  pub is_held: bool,
  /// Whether the running game's loop replays a recording, letting the player's commands go; not while none runs.
  pub is_replaying: bool,
  /// What the running game's loop took by its latest frame; none while no game runs or before its first frame.
  pub taken: Option<GamePlayerTaken>,
  /// Radians a mouse count turns a view: the input settings'.
  pub sensitivity: f32,
  /// The instant the input is taken at.
  pub now: Instant,
}
