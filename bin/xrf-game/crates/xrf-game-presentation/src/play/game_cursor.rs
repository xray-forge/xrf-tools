use xrf_game_platform::{PlatformWindow, PlatformWindowCommand};

/// Owner of the window cursor and typed text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GameCursor {
  /// View: the cursor is grabbed and its motion turns the control rotation; no text is typed.
  View,
  /// Layer holding keyboard and mouse, such as the open console: the cursor is free and text is typed.
  Layer,
  /// Nobody: window input plays nothing, so the cursor is free to leave or close the window, and no text is typed.
  Nobody,
}

impl GameCursor {
  /// Returns the cursor owner for a layer holding input (`is_seized`) and window input playing (`is_playing`).
  pub(crate) fn of(is_seized: bool, is_playing: bool) -> Self {
    match (is_playing, is_seized) {
      (false, _) => Self::Nobody,
      (true, true) => Self::Layer,
      (true, false) => Self::View,
    }
  }

  /// Hands the cursor and typed text of `window` to this owner.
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
