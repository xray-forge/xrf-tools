use xrf_math::glam::Vec3;

/// The walking player touching ground after a fall, a jump's descent included (`CActor_on_land`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovementLanding {
  /// Feet in engine space where it landed.
  pub feet: Vec3,
  /// Ground game material id in `gamemtl.xr` landed on; `None` where the ground had none.
  pub ground_material: Option<u16>,
  /// Speed downwards in m/s at the moment of contact.
  pub speed: f32,
}
