use xrf_math::Vector3d;

/// An entry of `[levels]` in `configs/game_levels.ltx` (`read_levels`).
#[derive(Clone, Debug, PartialEq)]
pub struct SpawnGameLevel {
  /// Section of the level, such as `level108` for vanilla's zaton.
  pub section: String,
  /// Directory of the level under `levels/`.
  pub name: String,
  /// Name used for the level in a graph point's connection.
  pub caption: String,
  pub id: u8,
  /// Offset of the level in the shared world.
  pub offset: Vector3d,
}
