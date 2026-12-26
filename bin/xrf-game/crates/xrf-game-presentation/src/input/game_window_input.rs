use xrf_game_platform::{PlatformEvent, PlatformEventKind};

use crate::input::game_window_takeover::GameWindowTakeover;

/// Whether the window's input (keyboard, mouse, gamepads and focus) plays, kept for the run and never recorded.
///
/// The command line and `window_input` set it. While it is off, only input added by layers plays, such as the control
/// endpoint's, so an agent's run keeps its pose. Ctrl+Shift+F10 (`GameWindowTakeover`) turns it back on, and closing
/// and resizing the window always work.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GameWindowInput {
  is_playing: bool,
  /// Whether layers must still release the input held when it was turned off.
  is_release_due: bool,
  /// Tracker of the takeover chord.
  takeover: GameWindowTakeover,
}

impl Default for GameWindowInput {
  /// Creates window input that plays.
  fn default() -> Self {
    Self::of_playing(true)
  }
}

impl GameWindowInput {
  /// Log target of window input switches, shared with the bridge's session so one filter shows both.
  pub const LOG_TARGET: &'static str = "xrf_game::control";

  /// Notice the overlay shows while window input is off.
  pub const NOTICE: &'static str = "Window input is off: this window's keyboard and mouse play nothing while \
    an agent drives the game. Press Ctrl+Shift+F10 to take them back (the agent's console line window_input on does \
    too); closing the window quits the game.";

  /// Creates window input, playing when `is_playing`.
  pub fn of_playing(is_playing: bool) -> Self {
    Self {
      is_playing,
      is_release_due: false,
      takeover: GameWindowTakeover::default(),
    }
  }

  /// Returns whether window input plays.
  pub fn is_playing(&self) -> bool {
    self.is_playing
  }

  /// Sets whether window input plays, returning whether that changed. Turning it off makes `take_release` due.
  pub fn set_playing(&mut self, is_playing: bool) -> bool {
    if self.is_playing == is_playing {
      return false;
    }

    self.is_playing = is_playing;
    self.is_release_due |= !is_playing;

    true
  }

  /// Returns whether layers must release held input, once per time it was turned off.
  pub fn take_release(&mut self) -> bool {
    std::mem::take(&mut self.is_release_due)
  }

  /// Returns the notice, or `None` while window input plays.
  pub fn get_notice(&self) -> Option<&'static str> {
    (!self.is_playing).then_some(Self::NOTICE)
  }

  /// Drops window input from `events` while it is off, returning whether the takeover chord requested it back.
  ///
  /// It must run before layers add their own events. The chord's keys stay hidden until released, so F10 never reaches
  /// a layer. While input plays, the chord is ordinary keys.
  pub fn filter(&mut self, events: &mut Vec<PlatformEvent>) -> bool {
    let is_playing: bool = self.is_playing;
    let takeover: &mut GameWindowTakeover = &mut self.takeover;
    let mut is_taken_back: bool = false;

    events.retain(|event| {
      if takeover.follow(&event.kind) {
        return false;
      }

      if is_playing || !Self::is_input(&event.kind) {
        return true;
      }

      is_taken_back |= takeover.take(&event.kind);

      false
    });

    if is_taken_back {
      log::info!(
        target: Self::LOG_TARGET,
        "Ctrl+Shift+F10 takes the window's keyboard and mouse back from the bridge"
      );
    }

    is_taken_back
  }

  /// Returns whether `kind` is input rather than a window notification.
  fn is_input(kind: &PlatformEventKind) -> bool {
    match kind {
      PlatformEventKind::Quit | PlatformEventKind::Resized { .. } | PlatformEventKind::Shown { .. } => false,
      PlatformEventKind::Focused { .. }
      | PlatformEventKind::Key { .. }
      | PlatformEventKind::Text { .. }
      | PlatformEventKind::MouseMoved { .. }
      | PlatformEventKind::MouseButton { .. }
      | PlatformEventKind::MouseWheel { .. }
      | PlatformEventKind::GamepadAdded { .. }
      | PlatformEventKind::GamepadRemoved { .. }
      | PlatformEventKind::GamepadButton { .. }
      | PlatformEventKind::GamepadAxis { .. } => true,
    }
  }
}
