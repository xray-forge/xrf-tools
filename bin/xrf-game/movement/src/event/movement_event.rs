use crate::event::movement_step::MovementStep;

/// One-off movement event for presentation, in order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MovementEvent {
  Step(MovementStep),
}
