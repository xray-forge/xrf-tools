use xrf_game_serialization::StateSerialize;

use crate::intent::movement_action::MovementAction;
use crate::intent::movement_input_kind::MovementInputKind;
use crate::intent::movement_lean::MovementLean;

/// Movement keys of a controller: the actions held, the presses of the sprint toggle and the toggled lean.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, StateSerialize)]
pub struct MovementInputState {
  held: [bool; MovementAction::ALL.len()],
  /// Presses of the sprint toggle, wrapping. The body counts those since its last read and keeps whether sprinting is
  /// on.
  sprint_presses: u8,
  /// Lean left on under the `lookout_toggle` setting. It is kept when every key is released, as in X-Ray.
  toggled_lean: Option<MovementLean>,
}

impl MovementInputState {
  pub fn is_held(&self, action: MovementAction) -> bool {
    self.held[action.get_index()]
  }

  /// Returns `1` while only `positive` is held, `-1` while only `negative` is, and `0` otherwise.
  pub fn get_axis(&self, positive: MovementAction, negative: MovementAction) -> f32 {
    f32::from(i8::from(self.is_held(positive)) - i8::from(self.is_held(negative)))
  }

  /// Returns the wrapping count of sprint toggle presses, which the body compares with the count it last read.
  pub fn get_sprint_presses(&self) -> u8 {
    self.sprint_presses
  }

  /// Returns the side to lean to, held or toggled, or `None` for both sides at once, which X-Ray refuses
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

  /// Applies `kind`, counting each new press of the sprint toggle.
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
      // A press for the current side turns the lean off, and one for the other side switches to it.
      MovementInputKind::ToggleLean(lean) => {
        self.toggled_lean = (self.toggled_lean != Some(lean)).then_some(lean);
      }
      MovementInputKind::ReleaseAll => self.held = [false; MovementAction::ALL.len()],
    }
  }
}
