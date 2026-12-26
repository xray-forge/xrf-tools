use xrf_game_platform::{PlatformWindow, PlatformWindowCommand};

/// Owner of the window cursor and typed text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GameCursor {
  /// View: the cursor is grabbed, its motion turns the control rotation, and no text is typed.
  View,
  /// Layer that holds keyboard and mouse, such as the open console: the cursor is free and text is typed.
  Layer,
  /// Nobody, while window input is off: the cursor is free and no text is typed.
  Nobody,
}

impl GameCursor {
  /// Returns the owner for whether a layer holds input (`is_seized`) and window input plays (`is_playing`).
  pub(crate) fn of(is_seized: bool, is_playing: bool) -> Self {
    match (is_playing, is_seized) {
      (false, _) => Self::Nobody,
      (true, true) => Self::Layer,
      (true, false) => Self::View,
    }
  }

  /// Applies this owner to the cursor and text input of `window`.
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
