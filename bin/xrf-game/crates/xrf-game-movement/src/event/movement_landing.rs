use xrf_math::glam::Vec3;

use crate::event::movement_crash::MovementCrash;

/// Landing of a mover after a fall or a jump (`CActor_on_land`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovementLanding {
  /// Feet in engine space at the landing.
  pub feet: Vec3,
  /// Game material id in `gamemtl.xr` landed in: the passable one the body stands in, else the ground's; `None` without
  /// either.
  pub material: Option<u16>,
  /// Downward speed in m/s at the moment of contact.
  pub speed: f32,
  /// Damage of a landing past the actor's least crash speed; `None` for a creature not moved by keys.
  pub crash: Option<MovementCrash>,
}
