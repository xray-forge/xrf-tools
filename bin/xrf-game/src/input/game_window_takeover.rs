use std::collections::BTreeSet;

use xrf_game_command::CommandDeclaration;
use xrf_game_platform::{PlatformEventKind, PlatformScancode};

use crate::console::commands::input::game_window_input_command::{GameWindowInputArguments, GameWindowInputCommand};

/// Ctrl+Shift+F10 chord restoring window input while it is off, deliberate so stray input cannot take over an agent's
/// run. It tracks modifiers whether input plays or not and, once taken, hides the releases of its keys so no layer sees
/// an unmatched release. It runs in `GameWindowInput::filter` before any layer, since the chord is the only window
/// input that passes while off, so it works in every run, a release run's with no tools among its layers.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct GameWindowTakeover {
  /// Control and Shift keys held.
  held: BTreeSet<PlatformScancode>,
  /// Chord keys still held since it was taken, whose releases are hidden.
  swallowed: BTreeSet<PlatformScancode>,
}

impl GameWindowTakeover {
  /// Chord key, F10, named by the notice (`GameWindowInput::NOTICE`).
  const KEY: PlatformScancode = PlatformScancode::F10;

  /// Left and right Control.
  const CONTROLS: [PlatformScancode; 2] = [PlatformScancode::LEFT_CONTROL, PlatformScancode::RIGHT_CONTROL];

  /// Left and right Shift.
  const SHIFTS: [PlatformScancode; 2] = [PlatformScancode::LEFT_SHIFT, PlatformScancode::RIGHT_SHIFT];

  /// Creates the line the chord runs, `window_input on`, one every run holds (`create_release_line`): the person at
  /// the machine can always take the keyboard and mouse back. `None` for a line refused, which only a declaration past
  /// its own bounds makes, logged as the error it is.
  pub(crate) fn create_line() -> Option<String> {
    GameWindowInputCommand::create_release_line(&GameWindowInputArguments { switch: Some(true) })
      .inspect_err(|refusal| log::error!("The takeover chord's line is refused: {refusal}"))
      .ok()
  }

  /// Tracks window event `kind`, returning whether to hide it: a repeat or release of a taken chord key. Modifiers are
  /// tracked either way; lost focus clears them.
  pub(crate) fn follow(&mut self, kind: &PlatformEventKind) -> bool {
    match kind {
      PlatformEventKind::Key { scancode, is_down, .. } => {
        if Self::is_modifier(*scancode) {
          if *is_down {
            self.held.insert(*scancode);
          } else {
            self.held.remove(scancode);
          }
        }

        if !self.swallowed.contains(scancode) {
          return false;
        }

        if !*is_down {
          self.swallowed.remove(scancode);
        }

        true
      }
      PlatformEventKind::Focused { is_focused: false } => {
        self.held.clear();
        self.swallowed.clear();

        false
      }
      _ => false,
    }
  }

  /// Returns whether `kind` presses the chord with the held modifiers, ignoring repeats; once taken, its held keys are
  /// hidden until released.
  pub(crate) fn take(&mut self, kind: &PlatformEventKind) -> bool {
    let is_chord: bool = matches!(
      kind,
      PlatformEventKind::Key {
        scancode: Self::KEY,
        is_down: true,
        is_repeat: false,
      }
    ) && Self::CONTROLS.iter().any(|key| self.held.contains(key))
      && Self::SHIFTS.iter().any(|key| self.held.contains(key));

    if is_chord {
      self.swallowed.extend(self.held.iter().copied());
      self.swallowed.insert(Self::KEY);
    }

    is_chord
  }

  /// Returns whether `scancode` is a Control or Shift key.
  fn is_modifier(scancode: PlatformScancode) -> bool {
    Self::CONTROLS.contains(&scancode) || Self::SHIFTS.contains(&scancode)
  }
}
