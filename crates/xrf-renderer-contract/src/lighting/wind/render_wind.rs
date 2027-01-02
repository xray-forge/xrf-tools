use xrf_math::glam::Vec2;

/// Speed of the strongest wind in metres a second, at which every wind effect reaches its maximum.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub const RENDER_STRONGEST_WIND: f32 = 20.0;

/// Wind of the weather, which moves the foliage, tilts the rain and drives refractive water and gusts on wet surfaces.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RenderWind {
  /// Bearing the wind blows towards in radians: 0 along renderer `-z`, a quarter turn along `x`.
  pub direction: f32,
  /// Speed in metres a second.
  pub speed: f32,
}

impl RenderWind {
  /// Returns the unit vector the wind blows along, in renderer `x` and `z`.
  pub fn get_downwind(&self) -> Vec2 {
    let (sine, cosine): (f32, f32) = self.direction.sin_cos();

    Vec2::new(sine, -cosine)
  }

  /// Returns the wind's strength as a share of [`RENDER_STRONGEST_WIND`], from 0 to 1.
  pub fn get_strength(&self) -> f32 {
    Self::get_strength_of(self.speed)
  }

  /// Returns the strength of a wind of `speed` metres a second as a share of [`RENDER_STRONGEST_WIND`], from 0 to 1.
  pub fn get_strength_of(speed: f32) -> f32 {
    (speed / RENDER_STRONGEST_WIND).clamp(0.0, 1.0)
  }
}
