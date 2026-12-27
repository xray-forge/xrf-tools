use crate::function::world::in_state_condition::InStateCondition;

/// What a function reads of the game that tells of its changes, so what waits for a condition on it is evaluated again
/// only then.
#[derive(Clone, Debug)]
pub enum GameFunctionRead {
  /// State of a state machine.
  State(InStateCondition),
  /// How many items of this name anything holds.
  Items(String),
  /// Who is inside the volume of this name.
  Volume(String),
}
