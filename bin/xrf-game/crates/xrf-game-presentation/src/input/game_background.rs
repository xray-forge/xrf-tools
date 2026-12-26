use xrf_game_platform::{PlatformEvent, PlatformEventKind, PlatformWindow};

use crate::input::game_window_input::GameWindowInput;

/// Tracks whether the game is in the background, which mutes its sound and applies the background frame limit.
///
/// The game is in the background while its window is unfocused, minimised or hidden and window input plays. With window
/// input off, as in an agent's run, it never is, so checks and measurements run with sound at the full frame rate. The
/// state is never sent to the loop or recorded.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GameBackground {
  is_focused: bool,
  is_shown: bool,
  /// Background state at the last `take_change`; `None` before the first.
  taken: Option<bool>,
}

impl GameBackground {
  /// Creates the state from `window`. A window not yet shown has no focus, so the game starts in the background.
  pub(crate) fn of_window(window: &PlatformWindow) -> Self {
    Self::of_state(window.is_focused(), !window.is_minimized())
  }

  /// Creates the state of a window from its focus and visibility.
  pub(crate) fn of_state(is_focused: bool, is_shown: bool) -> Self {
    Self {
      is_focused,
      is_shown,
      taken: None,
    }
  }

  /// Follows the window's focus and visibility through `events`, in order.
  ///
  /// It must see the events before window input drops any, so that input turned back on finds the right state.
  pub(crate) fn follow(&mut self, events: &[PlatformEvent]) {
    for event in events {
      match &event.kind {
        PlatformEventKind::Focused { is_focused } => self.is_focused = *is_focused,
        PlatformEventKind::Shown { is_shown } => self.is_shown = *is_shown,
        _ => {}
      }
    }
  }

  /// Returns whether the game is in the background under `window_input`.
  pub fn is_background(&self, window_input: &GameWindowInput) -> bool {
    window_input.is_playing() && !(self.is_focused && self.is_shown)
  }

  /// Returns whether the game is in the background when that changed since the last call or on the first, otherwise
  /// `None`.
  pub(crate) fn take_change(&mut self, window_input: &GameWindowInput) -> Option<bool> {
    let is_background: bool = self.is_background(window_input);

    if self.taken == Some(is_background) {
      return None;
    }

    self.taken = Some(is_background);

    Some(is_background)
  }
}
