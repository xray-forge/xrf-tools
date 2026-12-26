use crate::load::game_load_parts::GameLoadParts;

/// Level read while the running game plays on, to keep loaded beside the played one.
pub struct GameServerPreloaded<P: GameLoadParts> {
  /// Game graph level name.
  pub name: String,
  /// Parts that show the level.
  pub level: P::Level,
}
