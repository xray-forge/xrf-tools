use xrf_math::glam::Vec4;

/// Sun's sprite in the sky this frame: its texture, and its faded colour with its radius in `w`, as the lighting's
/// `sun_sprite` reads it.
#[derive(Clone, Debug)]
pub(crate) struct SunSprite {
  pub texture: String,
  pub look: Vec4,
}
