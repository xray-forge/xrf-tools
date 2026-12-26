/// Place where the game's window opens.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum PlatformDisplay {
  /// Desktop, visible to the player.
  #[default]
  Desktop,
  /// No screen: SDL opens nothing on the desktop and needs none, and frames are drawn offscreen.
  Offscreen,
}
