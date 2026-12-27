use xrf_game_serialization::StateSerialize;

use crate::combat::shot_aim::ShotAim;
use crate::intent::move_input::MoveInput;
use crate::intent::movement_heading::MovementHeading;

/// Continuous input to a creature's body, which stays until its controller changes it.
///
/// Player input and AI controllers write it the same way, and the body's systems only read it. One-shot input is in
/// [`crate::CreatureRequests`].
#[derive(Clone, Debug, Default, PartialEq, StateSerialize)]
pub struct CreatureIntent {
  /// Movement, by keys or as a velocity.
  pub input: MoveInput,
  /// Direction the body faces, without the recoil of its view.
  pub heading: MovementHeading,
  /// Aim of the firearm; `None` aims along the eye, for a creature that has one.
  pub aim: Option<ShotAim>,
}
