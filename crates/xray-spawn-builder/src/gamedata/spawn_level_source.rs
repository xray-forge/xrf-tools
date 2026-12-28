/// Files of one level, in memory.
#[derive(Clone, Debug)]
pub struct SpawnLevelSource {
  /// Directory of the level under `levels/`.
  pub name: String,
  /// Bytes of `level.ai`.
  pub ai_map: Vec<u8>,
  /// Bytes of `level.spawn`.
  pub spawn: Vec<u8>,
  /// Bytes of `level.game`; a level without it has no patrols.
  pub game: Option<Vec<u8>>,
}
