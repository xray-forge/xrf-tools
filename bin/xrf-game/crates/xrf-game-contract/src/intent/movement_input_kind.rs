use serde::{Deserialize, Serialize};

use crate::intent::movement_action::MovementAction;
use crate::intent::movement_lean::MovementLean;

/// Player input already mapped through bindings, so movement never sees keys or devices. Look direction is no input
/// kind: it comes as a `MovementHeading`, never mouse counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum MovementInputKind {
  /// Action key or button pressed or released.
  Action { action: MovementAction, is_pressed: bool },
  /// Lean key pressed where the player's `lookout_toggle` setting toggles leaning (`g_lookout_toggle`): it leans to
  /// that side until pressed again or the other side's key is pressed.
  ToggleLean(MovementLean),
  /// Every action released, as when the window loses focus and releases never arrive.
  ReleaseAll,
}
