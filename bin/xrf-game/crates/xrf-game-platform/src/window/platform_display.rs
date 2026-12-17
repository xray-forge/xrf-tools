/// Where the game's window is.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum PlatformDisplay {
  /// On the desktop, where the player sees it.
  #[default]
  Desktop,
  /// On no screen: SDL opens nothing on the desktop and needs none, and the window's frames are drawn offscreen.
  Offscreen,
}
