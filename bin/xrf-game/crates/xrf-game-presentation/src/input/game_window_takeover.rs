use xrf_collections::BTreeSet;
use xrf_game_command::CommandDeclaration;
use xrf_game_platform::{PlatformEventKind, PlatformScancode};

use crate::console::commands::input::game_window_input_command::{GameWindowInputArguments, GameWindowInputCommand};

/// Ctrl+Shift+F10 chord that turns window input back on, chosen so stray input cannot take over an agent's run.
///
/// It runs in `GameWindowInput::filter` before any layer, so it works in every run. Once taken, the releases of its
/// keys are hidden, so no layer sees an unmatched release.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct GameWindowTakeover {
  /// Control and Shift keys held.
  held: BTreeSet<PlatformScancode>,
  /// Keys of the taken chord that are still held.
  swallowed: BTreeSet<PlatformScancode>,
}

impl GameWindowTakeover {
  /// Key of the chord, F10, which `GameWindowInput::NOTICE` also names.
  const KEY: PlatformScancode = PlatformScancode::F10;

  /// Left and right Control.
  const CONTROLS: [PlatformScancode; 2] = [PlatformScancode::LEFT_CONTROL, PlatformScancode::RIGHT_CONTROL];

  /// Left and right Shift.
  const SHIFTS: [PlatformScancode; 2] = [PlatformScancode::LEFT_SHIFT, PlatformScancode::RIGHT_SHIFT];

  /// Creates the chord's console line, `window_input on`, which every run accepts.
  ///
  /// A refused line is logged and returns `None`; only a wrong command declaration causes one.
  pub fn create_line() -> Option<String> {
    GameWindowInputCommand::create_release_line(&GameWindowInputArguments { switch: Some(true) })
      .inspect_err(|refusal| log::error!("The takeover chord's line is refused: {refusal}"))
      .ok()
  }

  /// Tracks window event `kind`, returning whether to hide it as a repeat or release of a taken chord's key.
  ///
  /// Losing focus clears the tracked keys.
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

  /// Takes the chord when `kind` completes it, returning whether it did. Repeats are ignored.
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
