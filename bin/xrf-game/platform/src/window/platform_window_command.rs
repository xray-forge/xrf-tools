use crate::window::platform_size::PlatformSize;
use crate::window::platform_window_mode::PlatformWindowMode;

/// Window command from the game.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PlatformWindowCommand {
  /// Shows and raises the initially hidden window.
  Show,
  SetMode {
    mode: PlatformWindowMode,
  },
  /// Sets the windowed size in display logical units.
  SetSize {
    size: PlatformSize,
  },
  /// Hides and confines the cursor, reporting raw device motion, as a first-person view needs.
  GrabCursor {
    is_grabbed: bool,
  },
  /// Enables text input and any input method, as a console field needs.
  AcceptText {
    is_accepting: bool,
  },
}
