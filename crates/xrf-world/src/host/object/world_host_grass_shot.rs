use xrf_math::glam::Vec3;

/// Shot pushing the grass ahead of its muzzle, in renderer space (`CWeapon::FireTrace`,
/// `IGame_Persistent::GrassBendersAddShot`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldHostGrassShot {
  /// Key of the weapon; its next shot strengthens the push the previous one began.
  pub key: u64,
  /// Point 1.5 metres along the shot from where it was fired.
  pub position: Vec3,
  /// Flight direction, a unit vector.
  pub direction: Vec3,
}
