use xrf_game_alife::AlifeEvent;
use xrf_game_movement::MovementEvent;
use xrf_game_sound::SoundCue;

/// One-off event the game state tells presentation, in the order its systems told it, routed by system.
#[derive(Clone, Debug, PartialEq)]
pub enum GameEvent {
  Movement(MovementEvent),
  /// A sound the loop chose, which presentation only plays.
  Sound(SoundCue),
  Alife(AlifeEvent),
}
