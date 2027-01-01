use xrf_math::glam::Vec4;
use xrf_renderer_core::ShaderStruct;

/// Settings of placing the puddle sites, as the shader's `PuddleSites`.
///
/// `window` holds the map's centre in `x` and `z`, its half width and the height it is seen from. `shape` holds its
/// side in texels, its depth in metres and the side of a site cell in metres. `water_window` is the window of the water
/// map, which can differ while one of the maps waits for its draw. `fires` holds the nearest fires in `x` and `z`, two
/// a vector, with `NO_FIRE` in empty places.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "PuddleSites")]
#[expect(clippy::use_self, reason = "an array length in a field cannot name `Self`")]
pub(crate) struct PuddleSitesUniform {
  pub window: Vec4,
  pub shape: Vec4,
  pub water_window: Vec4,
  pub fires: [Vec4; PuddleSitesUniform::FIRE_PAIRS],
}

impl PuddleSitesUniform {
  /// Vectors of fires, two fires a vector.
  pub(crate) const FIRE_PAIRS: usize = 32;
  /// Coordinate of an empty fire in metres, farther than any site.
  pub(crate) const NO_FIRE: f32 = 1e9;
}
