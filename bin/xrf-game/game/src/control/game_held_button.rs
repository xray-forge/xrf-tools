use xrf_game_platform::PlatformMouseButton;

/// A mouse button the bridge's input holds down, with where it went down, so letting it go releases it there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GameHeldButton {
  /// The button.
  pub button: PlatformMouseButton,
  /// Where across the window it went down.
  pub x: f32,
  /// Where down the window it went down.
  pub y: f32,
}
