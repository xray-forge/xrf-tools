use std::collections::BTreeSet;

use xrf_game_platform::{PlatformEventKind, PlatformScancode};

/// The chord a person at the machine gives the window its input back by while it plays nothing: either Control, either
/// Shift and F10, pressed together, a repeat aside. A deliberate chord, so stray input reaching the focused window
/// during an agent's run cannot take the game over by accident. It follows the modifiers the window's keyboard holds
/// whether its input plays or not, and once the chord was taken, keeps the releases of the keys held for it from the
/// game, so none reaches a layer as a key let go that it never saw pressed.
///
/// Read where the window's events are dropped (`GameWindowInput::filter`), before any layer: the chord is the one thing
/// of the window's that decision lets through while the input is off, so its keys are named here rather than among the
/// developer layer's, which sees only what that decision passed.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct GameWindowTakeover {
  /// The Control and Shift keys the window's keyboard holds down.
  held: BTreeSet<PlatformScancode>,
  /// The chord's keys still held since it was taken, whose releases the game is not shown.
  swallowed: BTreeSet<PlatformScancode>,
}

impl GameWindowTakeover {
  /// The chord's key: F10, which the notice names with its modifiers (`GameWindowInput::NOTICE`).
  const KEY: PlatformScancode = PlatformScancode::F10;

  /// Either side's Control.
  const CONTROLS: [PlatformScancode; 2] = [PlatformScancode::LEFT_CONTROL, PlatformScancode::RIGHT_CONTROL];

  /// Either side's Shift.
  const SHIFTS: [PlatformScancode; 2] = [PlatformScancode::LEFT_SHIFT, PlatformScancode::RIGHT_SHIFT];

  /// Follows the window's event `kind` as delivered, answering whether the game is to be kept from it: a key of the
  /// chord already taken, pressed again or let go. The modifiers held are followed either way; a lost focus lets them
  /// all go, since their releases will never arrive.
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

  /// Whether `kind` presses the chord with the modifiers held now, a repeat aside; taken, every key held for it is kept
  /// from the game until it is let go.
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

  /// Whether `scancode` is a Control or a Shift key.
  fn is_modifier(scancode: PlatformScancode) -> bool {
    Self::CONTROLS.contains(&scancode) || Self::SHIFTS.contains(&scancode)
  }
}
