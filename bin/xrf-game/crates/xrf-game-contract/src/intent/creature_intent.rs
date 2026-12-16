use xrf_game_archive::Archived;

use crate::combat::shot_aim::ShotAim;
use crate::intent::movement_heading::MovementHeading;
use crate::intent::movement_input_state::MovementInputState;

/// What a creature's controller asks its body, as Unreal's `AController` drives a `APawn` through its input and
/// control rotation, held until the controller changes it: the movement keys held, the heading to face and where to aim
/// its firearm. The player's input writes the player's row and AI controllers write theirs, and the body's systems read
/// each the same way, so the player is one creature among others. What is asked once is a `CreatureRequests`.
#[derive(Clone, Debug, Default, PartialEq, Archived)]
pub struct CreatureIntent {
  /// The movement keys held and toggles pressed, which a body reads and never writes.
  pub input: MovementInputState,
  /// Where the body faces, before any kick its view took.
  pub heading: MovementHeading,
  /// Where its firearm aims, `None` along its eye where it has one.
  pub aim: Option<ShotAim>,
}
