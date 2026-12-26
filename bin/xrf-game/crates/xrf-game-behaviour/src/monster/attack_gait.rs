use serde::Serialize;

/// Movement state of an attacker's body.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AttackGait {
  /// On its feet, standing or walking.
  Standing,
  /// Running.
  Running,
  /// Off its feet, in a leap or thrown.
  InAir,
  /// Knocked down or staggering: it neither strikes nor fires.
  Helpless,
}
