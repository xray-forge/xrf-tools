#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum PlatformWindowMode {
  /// Framed, movable and resizable window.
  #[default]
  Windowed,
  /// Borderless over its whole display at the display's mode.
  Fullscreen,
}
