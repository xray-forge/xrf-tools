use xrf_math::glam::Vec3;

/// Per-frame inputs of a lens flare: the direction to the sun in view space and in the world, the sun's colour, how far
/// the flare has faded in, and the seconds since the last frame, over which its visibility eases.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FlareFrame {
  pub to_sun: Vec3,
  pub toward_sun: Vec3,
  pub color: Vec3,
  pub faded: f32,
  pub delta: f32,
}
