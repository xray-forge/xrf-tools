use crate::load::game_load_parts::GameLoadParts;

/// A level read while the running game plays on, for a run showing the game to keep loaded beside the level played.
pub struct GameServerPreloaded<P: GameLoadParts> {
  /// Game graph level name.
  pub name: String,
  /// What the level is shown by.
  pub level: P::Level,
}
