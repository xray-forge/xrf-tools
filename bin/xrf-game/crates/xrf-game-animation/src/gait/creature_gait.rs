use serde::Serialize;

use crate::gait::creature_kind::CreatureKind;

/// Body kind and speeds, in metres a second, of a creature section. They choose and scale its cycles.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct CreatureGait {
  pub kind: CreatureKind,
  pub walk_speed: f32,
  pub run_speed: f32,
}
