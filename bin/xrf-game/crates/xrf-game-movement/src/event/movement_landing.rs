use xrf_math::glam::Vec3;

use crate::event::movement_crash::MovementCrash;

/// A mover touching ground after a fall, a jump's descent included (`CActor_on_land`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovementLanding {
  /// Feet in engine space where it landed.
  pub feet: Vec3,
  /// Game material id in `gamemtl.xr` landed in: the passable one the body stands in, else the ground's; `None` where
  /// neither had one.
  pub material: Option<u16>,
  /// Speed downwards in m/s at the moment of contact.
  pub speed: f32,
  /// The hurt it does, landing past the actor's least crash speed; `None` for a creature not moved by keys.
  pub crash: Option<MovementCrash>,
}
