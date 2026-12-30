/// Lens of the player's view. Presentation draws through it, and movement keeps its near plane out of walls when the
/// actor leans.
pub struct PlayerLens;

impl PlayerLens {
  /// Vertical field of view in degrees without a sight, X-Ray's default (`g_fov`).
  pub const FIELD_OF_VIEW: f32 = 67.5;

  /// Distance of the near plane in metres (`VIEWPORT_NEAR`).
  pub const NEAR: f32 = 0.2;

  /// Returns the vertical field of view in degrees that shows things `magnification` times larger than
  /// `field_of_view` does.
  pub fn magnify(field_of_view: f32, magnification: f32) -> f32 {
    ((field_of_view.to_radians() / 2.0).tan() / magnification)
      .atan()
      .to_degrees()
      * 2.0
  }
}
