use xrf_math::glam::Vec3;

/// A shot pushing the grass ahead of its muzzle, as a firearm's adds a grass bender (`CWeapon::FireTrace`,
/// `IGame_Persistent::GrassBendersAddShot`), in renderer space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldHostGrassShot {
  /// The weapon's, a second shot of one strengthening the push its first began.
  pub key: u64,
  /// A metre and a half along the shot from where it was fired.
  pub position: Vec3,
  /// The way it flies, a unit vector.
  pub direction: Vec3,
}
