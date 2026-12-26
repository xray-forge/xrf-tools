/// Values from a creature's section that decide how blows move its body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyBuild {
  /// Kilograms.
  pub mass: f32,
  /// Least speed in m/s a blast must give the body to knock it down.
  pub knockdown_speed: f32,
  /// Factor on the impulse of the hit that kills the creature (`ph_skel_fatal_impulse_factor`).
  pub fatal_factor: f32,
}
