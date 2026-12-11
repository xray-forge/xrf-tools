/// The files of one level a spawn is built from, as bytes already in hand.
#[derive(Clone, Debug)]
pub struct SpawnLevelSource {
  /// The level's directory under `levels/`.
  pub name: String,
  /// Its `level.ai`.
  pub ai_map: Vec<u8>,
  /// Its `level.spawn`.
  pub spawn: Vec<u8>,
  /// Its `level.game`; a level without one has no patrols.
  pub game: Option<Vec<u8>>,
}
