use xrf_game_platform::{PlatformEvent, PlatformEventKind};

use crate::arguments::game_window_input_argument::GameWindowInputArgument;
use crate::input::game_window_takeover::GameWindowTakeover;

/// Whether the window's own input plays: its keyboard, mouse and gamepads, and its focus, which lets held keys go. The
/// one owner of it for the run: the command line sets it as play starts, the console's `window_input` changes it while
/// the game runs (the takeover chord, Ctrl+Shift+F10, runs its `on` from the window's keyboard while it is off), and
/// play reads it where the window's events are taken. Off, only what a layer feeds plays (the
/// control endpoint's input), so a run an agent drives holds the pose it was given whatever reaches the focused window;
/// the window's close and resize are its own either way.
///
/// Presentation's alone: a switch sends the loop nothing, is never recorded, and works while the game is paused and
/// during a replay. Turned off, it asks play once to let go of what the layers hold (`take_release`), as a layer's
/// seize does, since the releases of keys held then would never arrive.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct GameWindowInput {
  is_playing: bool,
  /// Whether it was turned off since play last let the layers' input go.
  is_release_due: bool,
  /// The chord a person at the machine takes the input back by while it is off.
  takeover: GameWindowTakeover,
}

impl Default for GameWindowInput {
  /// The window's input playing, as for anyone sitting at the game.
  fn default() -> Self {
    Self::of_playing(true)
  }
}

impl GameWindowInput {
  /// What the developer layer shows standing while the window's input plays nothing, so whoever sits at the machine
  /// knows why the game takes none of it and how it comes back.
  pub(crate) const NOTICE: &'static str = "Window input is off: this window's keyboard and mouse play nothing while \
    an agent drives the game. Press Ctrl+Shift+F10 to take them back (the agent's console line window_input on does \
    too); closing the window quits the game.";

  /// The window's input playing where `is_playing`, else ignored.
  pub(crate) fn of_playing(is_playing: bool) -> Self {
    Self {
      is_playing,
      is_release_due: false,
      takeover: GameWindowTakeover::default(),
    }
  }

  /// The window's input as the command line's `--window-input` starts it.
  pub(crate) fn of_argument(argument: GameWindowInputArgument) -> Self {
    Self::of_playing(argument == GameWindowInputArgument::On)
  }

  /// Whether the window's input plays.
  pub(crate) fn is_playing(&self) -> bool {
    self.is_playing
  }

  /// Lets the window's input play or not, answering whether that changed anything; turned off, play is asked to let
  /// go of what the layers hold.
  pub(crate) fn set_playing(&mut self, is_playing: bool) -> bool {
    if self.is_playing == is_playing {
      return false;
    }

    self.is_playing = is_playing;
    self.is_release_due |= !is_playing;

    true
  }

  /// Whether the layers should let go of what they hold, the window's input turned off since the last take.
  pub(crate) fn take_release(&mut self) -> bool {
    std::mem::take(&mut self.is_release_due)
  }

  /// What the developer layer shows standing now: the notice while the window's input plays nothing, none while it
  /// plays.
  pub(crate) fn get_notice(&self) -> Option<&'static str> {
    (!self.is_playing).then_some(Self::NOTICE)
  }

  /// Lets go of the window's input among `events`, as the platform delivered them, while it plays nothing, answering
  /// whether the takeover chord among them asked it back, which play then gives as the console's `window_input on`.
  /// The one place the window's events are dropped, before the layers feed theirs: while the input is off the chord is
  /// the one thing of the window's read, and kept from the game itself, so it never reaches a layer as F10; the keys
  /// held for it are kept from the game until let go, whether the input plays by then or not. While the input plays,
  /// the chord is nothing of its own and its keys play as any.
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

    is_taken_back
  }

  /// Whether `kind` is input rather than the window's own news.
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
