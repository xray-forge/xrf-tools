/// Outcome of a bullet meeting a surface (`CBulletManager::ObjectHit`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BulletHitOutcome {
  /// Went through untouched, as through a bush.
  Passed,
  /// Glanced off, losing more speed the squarer it met the surface.
  Ricocheted,
  /// Stopped in the material, too weak to pierce it.
  Stuck,
  /// Went through, slowed by the share of its piercing the material took and bent a little.
  Pierced,
}
