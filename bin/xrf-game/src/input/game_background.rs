use xrf_game_platform::{PlatformEvent, PlatformEventKind, PlatformWindow};

use crate::input::game_window_input::GameWindowInput;

/// Whether the game is in the background: its window unfocused, minimised or hidden while window input plays, which
/// mutes its sound and paces its frames by the background limit. A game an agent drives, window input off, is never in
/// the background, so its checks and measurements run heard and at the full frame rate. It follows every window event
/// before window input drops any, so input taken back finds the window as it stands. Presentation's alone, never sent
/// to the loop or recorded.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct GameBackground {
  is_focused: bool,
  is_shown: bool,
  /// Whether the game was in the background when last taken; none before the first take.
  taken: Option<bool>,
}

impl GameBackground {
  /// Creates it from how `window` stands now: a window not yet shown has no focus, so it starts in the background
  /// until shown and focused.
  pub(crate) fn of_window(window: &PlatformWindow) -> Self {
    Self::of_state(window.is_focused(), !window.is_minimized())
  }

  /// Creates it for a window focused when `is_focused` and shown when `is_shown`.
  pub(crate) fn of_state(is_focused: bool, is_shown: bool) -> Self {
    Self {
      is_focused,
      is_shown,
      taken: None,
    }
  }

  /// Follows the window's focus and whether it shows through `events`, in order.
  pub(crate) fn follow(&mut self, events: &[PlatformEvent]) {
    for event in events {
      match &event.kind {
        PlatformEventKind::Focused { is_focused } => self.is_focused = *is_focused,
        PlatformEventKind::Shown { is_shown } => self.is_shown = *is_shown,
        _ => {}
      }
    }
  }

  /// Returns whether the game is in the background with `window_input` as it stands.
  pub(crate) fn is_background(&self, window_input: &GameWindowInput) -> bool {
    window_input.is_playing() && !(self.is_focused && self.is_shown)
  }

  /// Takes whether the game is in the background with `window_input` as it stands, where that changed since the last
  /// take or at the first; none otherwise.
  pub(crate) fn take_change(&mut self, window_input: &GameWindowInput) -> Option<bool> {
    let is_background: bool = self.is_background(window_input);

    if self.taken == Some(is_background) {
      return None;
    }

    self.taken = Some(is_background);

    Some(is_background)
  }
}
