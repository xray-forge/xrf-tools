use crate::play::game_level_streaming_state::GameLevelStreamingState;

/// A level the view holds, the one shown or the one kept loaded beside it, and how far it has streamed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GameStreamedLevel {
  /// The level's name, as the load named it.
  pub name: String,
  pub state: GameLevelStreamingState,
}
