use serde::{Deserialize, Serialize};

use crate::camera::movement_camera::MovementCamera;
use crate::camera::movement_heading::MovementHeading;
use crate::input::movement_input::MovementInput;

/// External movement change, applied between steps.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MovementCommand {
  Input(MovementInput),
  /// Sets the absolute heading presentation turned the view to; movement moves along it but never turns the view
  /// itself.
  Face(MovementHeading),
  /// Places the camera, as the control endpoint's pose does; a walking actor moves there with its feet below the
  /// standing eye height and falls as physics allows.
  SetCamera(MovementCamera),
  /// Toggles between walking and flying, like noclip.
  ToggleMode,
}
