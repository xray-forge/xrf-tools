use xrf_math::glam::Vec3;

/// Gloss factor of `u_diffuse2s` (`r2_types.h`).
const GLOSS_FACTOR: f32 = 4.0;

/// Returns a light's specular strength from its colour, as `u_diffuse2s` computes it: the mean, raised by a power below
/// one.
///
/// With `is_linear` it is the plain mean, so specular scales with the light as diffuse does
/// (`RenderViewOptions::is_specular_linear`).
pub fn get_light_specular(color: Vec3, is_linear: bool) -> f32 {
  let mean: f32 = color.element_sum() / 3.0;

  GLOSS_FACTOR
    * if is_linear || mean >= 1.0 {
      mean
    } else {
      mean.powf(2.0 / 3.0)
    }
}
