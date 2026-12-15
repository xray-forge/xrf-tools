use xrf_game_platform::PlatformMouseButton;

/// Mouse button held by bridge input, with its press position for the release.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GameHeldButton {
  /// Button.
  pub(crate) button: PlatformMouseButton,
  /// Press x in the window.
  pub(crate) x: f32,
  /// Press y in the window.
  pub(crate) y: f32,
}
