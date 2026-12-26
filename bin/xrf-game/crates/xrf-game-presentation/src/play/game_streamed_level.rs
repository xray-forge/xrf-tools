use crate::play::game_level_streaming_state::GameLevelStreamingState;

/// Level the view holds, shown or preloaded, and its streaming state.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GameStreamedLevel {
  /// Name of the level, as its load called it.
  pub name: String,
  pub state: GameLevelStreamingState,
}
