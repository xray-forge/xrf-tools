use xrf_game_endpoint::GameEndpoint;
use xrf_game_platform::{PlatformEvent, PlatformEventKind};

use crate::arguments::game_window_input_argument::GameWindowInputArgument;
use crate::input::game_window_takeover::GameWindowTakeover;

/// Whether window input (keyboard, mouse, gamepads and focus) plays, owned for the run: set by the command line and
/// `window_input`, and read where window events are taken. Off, only layer-fed input such as the control endpoint
/// plays, so agent runs keep their pose; Ctrl+Shift+F10 (`GameWindowTakeover`) runs `window_input on`, and close and
/// resize always work. It belongs to presentation, is never recorded, and turning it off asks play once to release held
/// layer input (`take_release`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct GameWindowInput {
  is_playing: bool,
  /// Whether it was turned off since layers last released input.
  is_release_due: bool,
  /// Takeover chord tracker.
  takeover: GameWindowTakeover,
}

impl Default for GameWindowInput {
  /// Creates playing window input.
  fn default() -> Self {
    Self::of_playing(true)
  }
}

impl GameWindowInput {
  /// Notice the overlay shows while window input is off, saying why and how to restore it.
  pub(crate) const NOTICE: &'static str = "Window input is off: this window's keyboard and mouse play nothing while \
    an agent drives the game. Press Ctrl+Shift+F10 to take them back (the agent's console line window_input on does \
    too); closing the window quits the game.";

  /// Creates window input, playing when `is_playing`.
  pub(crate) fn of_playing(is_playing: bool) -> Self {
    Self {
      is_playing,
      is_release_due: false,
      takeover: GameWindowTakeover::default(),
    }
  }

  /// Creates window input from `--window-input`.
  pub(crate) fn of_argument(argument: GameWindowInputArgument) -> Self {
    Self::of_playing(argument == GameWindowInputArgument::On)
  }

  /// Returns whether window input plays.
  pub(crate) fn is_playing(&self) -> bool {
    self.is_playing
  }

  /// Sets whether window input plays, returning whether it changed; turning it off asks play to release layer input.
  pub(crate) fn set_playing(&mut self, is_playing: bool) -> bool {
    if self.is_playing == is_playing {
      return false;
    }

    self.is_playing = is_playing;
    self.is_release_due |= !is_playing;

    true
  }

  /// Takes whether layers should release held input.
  pub(crate) fn take_release(&mut self) -> bool {
    std::mem::take(&mut self.is_release_due)
  }

  /// Returns the notice while window input is off.
  pub(crate) fn get_notice(&self) -> Option<&'static str> {
    (!self.is_playing).then_some(Self::NOTICE)
  }

  /// Drops window input from `events` while off, returning whether the takeover chord asked for it back. It is the only
  /// place window events are dropped, before layers add theirs; the chord's keys are kept from the game until released,
  /// so F10 never reaches a layer. While input plays, the chord is ordinary keys.
  pub(crate) fn filter(&mut self, events: &mut Vec<PlatformEvent>) -> bool {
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
        target: GameEndpoint::LOG_TARGET,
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
