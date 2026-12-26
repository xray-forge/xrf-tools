use serde::Serialize;

/// Walking and running speeds of a creature section, in metres a second. They choose and scale its cycles.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct CreatureGait {
  pub walk_speed: f32,
  pub run_speed: f32,
}
