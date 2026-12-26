use serde::Serialize;

/// How an attacker's body goes as it strikes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AttackGait {
  /// On its feet, standing or walking.
  Standing,
  /// On the run.
  Running,
  /// Off its feet, in a leap or thrown.
  InAir,
  /// Knocked down or staggering: it neither strikes nor fires.
  Helpless,
}
