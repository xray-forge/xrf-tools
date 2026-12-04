/// How fast a creature section walks and runs in metres a second, the speeds its cycles are chosen and scaled by.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CreatureGait {
  pub walk_speed: f32,
  pub run_speed: f32,
}
