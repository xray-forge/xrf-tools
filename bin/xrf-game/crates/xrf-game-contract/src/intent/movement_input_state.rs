use xrf_game_archive::Archived;

use crate::intent::movement_action::MovementAction;
use crate::intent::movement_input_kind::MovementInputKind;
use crate::intent::movement_lean::MovementLean;

/// What a controller asks with its movement keys: the actions held, the sprint toggle's presses counted and a toggled
/// lean, read by movement modes each step and written by the controller alone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Archived)]
pub struct MovementInputState {
  held: [bool; MovementAction::ALL.len()],
  /// Presses of the sprint toggle, wrapping: the body counts those since it last read it, and whether sprinting is on
  /// is the body's own state.
  sprint_presses: u8,
  /// Lean the `lookout_toggle` setting's presses left on, kept through a release of every key as X-Ray keeps it.
  toggled_lean: Option<MovementLean>,
}

impl MovementInputState {
  pub fn is_held(&self, action: MovementAction) -> bool {
    self.held[action.get_index()]
  }

  /// Returns `1` while only `positive` is held, `-1` while only `negative` is, else `0`.
  pub fn get_axis(&self, positive: MovementAction, negative: MovementAction) -> f32 {
    f32::from(i8::from(self.is_held(positive)) - i8::from(self.is_held(negative)))
  }

  /// Returns the sprint toggle's presses counted, wrapping, which the body compares with the count it last read.
  pub fn get_sprint_presses(&self) -> u8 {
    self.sprint_presses
  }

  /// Returns the side the player asks to lean to, held or toggled; `None` for both sides at once, which X-Ray refuses
  /// (`g_cl_ValidateMState`).
  pub fn get_lean(&self) -> Option<MovementLean> {
    let is_left: bool = self.is_held(MovementAction::LeanLeft) || self.toggled_lean == Some(MovementLean::Left);
    let is_right: bool = self.is_held(MovementAction::LeanRight) || self.toggled_lean == Some(MovementLean::Right);

    match (is_left, is_right) {
      (true, false) => Some(MovementLean::Left),
      (false, true) => Some(MovementLean::Right),
      _ => None,
    }
  }

  /// Returns whether any action is held.
  pub fn is_any_held(&self) -> bool {
    self.held.contains(&true)
  }

  /// Applies `kind`: a press or release, counting a press of the sprint toggle, a lean toggle, or releasing everything.
  pub fn apply(&mut self, kind: MovementInputKind) {
    match kind {
      MovementInputKind::Action {
        action: MovementAction::Sprint,
        is_pressed,
      } => {
        if is_pressed && !self.is_held(MovementAction::Sprint) {
          self.sprint_presses = self.sprint_presses.wrapping_add(1);
        }

        self.held[MovementAction::Sprint.get_index()] = is_pressed;
      }
      MovementInputKind::Action { action, is_pressed } => self.held[action.get_index()] = is_pressed,
      // A press of the leaning side turns it off; of the other, switches to it.
      MovementInputKind::ToggleLean(lean) => {
        self.toggled_lean = (self.toggled_lean != Some(lean)).then_some(lean);
      }
      MovementInputKind::ReleaseAll => self.held = [false; MovementAction::ALL.len()],
    }
  }
}
