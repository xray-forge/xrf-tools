use xrf_game_platform::{PlatformWindow, PlatformWindowCommand};

/// Whom the window's cursor and typed text are for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GameCursor {
  /// The view: the cursor is grabbed and its motion turns the look; no text is typed.
  View,
  /// A layer holding the keyboard and the mouse, as the console does while open: the cursor is free and text is typed.
  Layer,
  /// Nobody: the window's input plays nothing, so the cursor is left free to leave or close the window by, and no text
  /// is typed.
  Nobody,
}

impl GameCursor {
  /// Whom the cursor is for while a layer holds the keyboard and the mouse (`is_seized`) or none does, and the window's
  /// input plays (`is_playing`) or not.
  pub(crate) fn of(is_seized: bool, is_playing: bool) -> Self {
    match (is_playing, is_seized) {
      (false, _) => Self::Nobody,
      (true, true) => Self::Layer,
      (true, false) => Self::View,
    }
  }

  /// Hands `window`'s cursor and typed text to whom they are for.
  pub(crate) fn hand(self, window: &mut PlatformWindow) {
    for command in [
      PlatformWindowCommand::GrabCursor {
        is_grabbed: self == Self::View,
      },
      PlatformWindowCommand::AcceptText {
        is_accepting: self == Self::Layer,
      },
    ] {
      if let Err(error) = window.apply(command) {
        log::warn!("The window did not take {command:?}: {error}");
      }
    }
  }
}
