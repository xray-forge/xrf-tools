use xrf_game_alife::AlifeEvent;
use xrf_game_movement::MovementEvent;

/// One-off event the game state tells presentation, in the order its systems told it, routed by system.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GameEvent {
  Movement(MovementEvent),
  Alife(AlifeEvent),
}
