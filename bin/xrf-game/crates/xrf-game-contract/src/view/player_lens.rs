/// Lens of the player's view. Presentation draws through it, and movement keeps its near plane out of walls when the
/// actor leans.
pub struct PlayerLens;

impl PlayerLens {
  /// Vertical field of view in degrees, X-Ray's default (`g_fov`).
  pub const FIELD_OF_VIEW: f32 = 67.5;

  /// Distance of the near plane in metres (`VIEWPORT_NEAR`).
  pub const NEAR: f32 = 0.2;
}
