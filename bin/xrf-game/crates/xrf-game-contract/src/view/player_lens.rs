/// The lens the player sees the world through. Presentation draws through it, and movement keeps the eye of a leaning
/// actor where its near plane meets no wall.
pub struct PlayerLens;

impl PlayerLens {
  /// Vertical field of view in degrees, X-Ray's default (`g_fov`).
  pub const FIELD_OF_VIEW: f32 = 67.5;

  /// Near plane's distance in metres (`VIEWPORT_NEAR`).
  pub const NEAR: f32 = 0.2;
}
