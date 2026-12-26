use xrf_game_objects::ObjectId;

use crate::event::movement_event::MovementEvent;

/// Movement event with the creature that moved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MoverEvent {
  pub mover: ObjectId,
  pub event: MovementEvent,
}
