/// What became of a bullet meeting a face (`CBulletManager::ObjectHit`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BulletHitOutcome {
  /// Went through untouched: the material lets every bullet pass, like a bush.
  Passed,
  /// Glanced off, slowed by how square it met the face.
  Ricocheted,
  /// Stopped in the material, too weak to pierce it.
  Stuck,
  /// Went through, slowed by the share of its piercing the material took, its way bent a little.
  Pierced,
}
