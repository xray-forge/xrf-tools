use xrf_game_objects::{StateDigest, StateHasher};

use crate::input::movement_action::MovementAction;
use crate::input::movement_input_kind::MovementInputKind;
use crate::input::movement_lean::MovementLean;

/// Held actions, the sprint toggle and a toggled lean, read by movement modes each step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MovementInputState {
  held: [bool; MovementAction::ALL.len()],
  is_sprinting: bool,
  /// Lean the `lookout_toggle` setting's presses left on, kept through a release of every key as X-Ray keeps it.
  toggled_lean: Option<MovementLean>,
}

impl StateDigest for MovementInputState {
  /// Digests each action's held state in `MovementAction::ALL` order, then the sprint toggle and the toggled lean.
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      held,
      is_sprinting,
      toggled_lean,
    } = self;

    held.digest(hasher);
    is_sprinting.digest(hasher);
    toggled_lean.digest(hasher);
  }
}

impl MovementInputState {
  pub fn is_held(&self, action: MovementAction) -> bool {
    self.held[action.get_index()]
  }

  /// Returns `1` while only `positive` is held, `-1` while only `negative` is, else `0`.
  pub fn get_axis(&self, positive: MovementAction, negative: MovementAction) -> f32 {
    f32::from(i8::from(self.is_held(positive)) - i8::from(self.is_held(negative)))
  }

  /// Returns whether sprinting is toggled on.
  pub fn is_sprinting(&self) -> bool {
    self.is_sprinting
  }

  /// Turns sprinting off, as stopping does.
  pub fn stop_sprinting(&mut self) {
    self.is_sprinting = false;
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

  /// Applies `kind`: a press or release, a sprint toggle, a lean toggle, or releasing everything.
  pub fn apply(&mut self, kind: MovementInputKind) {
    match kind {
      MovementInputKind::Action {
        action: MovementAction::Sprint,
        is_pressed,
      } => {
        if is_pressed && !self.is_held(MovementAction::Sprint) {
          self.is_sprinting = !self.is_sprinting;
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
