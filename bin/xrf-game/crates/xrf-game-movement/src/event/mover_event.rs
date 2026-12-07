use xrf_game_objects::ObjectId;

use crate::event::movement_event::MovementEvent;

/// What a mover's step did, told with the creature that moved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MoverEvent {
  pub mover: ObjectId,
  pub event: MovementEvent,
}
