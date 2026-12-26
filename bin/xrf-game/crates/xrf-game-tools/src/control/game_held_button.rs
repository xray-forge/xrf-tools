use xrf_game_platform::PlatformMouseButton;

/// Mouse button held by bridge input, with its press position in the window for the release.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GameHeldButton {
  /// Button.
  pub(crate) button: PlatformMouseButton,
  /// Horizontal press position in the window.
  pub(crate) x: f32,
  /// Vertical press position in the window.
  pub(crate) y: f32,
}
