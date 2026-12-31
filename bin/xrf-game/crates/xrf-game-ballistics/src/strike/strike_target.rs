use crate::target::bullet_target::BulletTarget;

/// Body part that a strike hits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StrikeTarget {
  pub target: BulletTarget,
  /// Share of the strike's whole hit that it takes: 1 for the first target.
  pub share: f32,
}
