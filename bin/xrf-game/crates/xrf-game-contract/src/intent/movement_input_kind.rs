use serde::{Deserialize, Serialize};

use crate::intent::movement_action::MovementAction;
use crate::intent::movement_lean::MovementLean;

/// Change of the movement input, already mapped through the bindings. The look direction is a `MovementHeading`
/// instead.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum MovementInputKind {
  /// Press or release of an action's key or button.
  Action { action: MovementAction, is_pressed: bool },
  /// Press of a lean key under the `lookout_toggle` setting (`g_lookout_toggle`), which leans to that side until the
  /// same key or the other side's is pressed.
  ToggleLean(MovementLean),
  /// Release of every action, as when the window loses focus and the releases never arrive.
  ReleaseAll,
}
