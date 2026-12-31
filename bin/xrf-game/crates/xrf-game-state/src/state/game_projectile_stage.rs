use serde::Serialize;

/// Stage of a projectile's flight.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum GameProjectileStage {
  /// Its engine drives it.
  Burning,
  /// It flies by its speed alone.
  Flying,
  /// It lies still until its fuse ends it.
  Resting,
}

impl GameProjectileStage {
  pub fn get_name(self) -> &'static str {
    match self {
      Self::Burning => "burning",
      Self::Flying => "flying",
      Self::Resting => "resting",
    }
  }
}
