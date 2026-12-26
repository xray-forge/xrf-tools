use xrf_math::glam::Vec2;

/// Rings the refractive drops leave this frame, which the water and the puddles ripple by: the tile they wrap over
/// (`RainUniform::get_rings`), 0 without them, their reach in metres and their strength.
///
/// The aim is the offset of the drops' square from the eye in renderer `x` and `z`, within which a ring belongs to a
/// drop seen landing.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DropRings {
  pub tile: f32,
  pub reach: f32,
  pub strength: f32,
  pub aim: Vec2,
}
