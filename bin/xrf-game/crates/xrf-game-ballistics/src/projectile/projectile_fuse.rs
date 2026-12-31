use serde::Serialize;
use xrf_game_definition::Definition;

/// Fuse of a projectile: what ends its flight.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct ProjectileFuse {
  /// Time from the throw to its end; without it, only a contact ends it.
  #[field(above = 0, max = 86400, unit = "seconds")]
  pub time: Option<f32>,
  /// Whether the first thing it hits ends it.
  #[field(default = false)]
  pub on_contact: bool,
}
