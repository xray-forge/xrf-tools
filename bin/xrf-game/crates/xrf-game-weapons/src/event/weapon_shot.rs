use xrf_game_objects::ObjectId;

/// A round that left the barrel, with what its bullets carry, as `CWeapon::FireTrace` hands them to
/// `CShootingObject::FireBullet`: the dispersion each of its pellets draws from, and the speed, power, impulse, range
/// and piercing of each, the round's factors applied. Where it leaves from and toward is the holder's eye.
#[derive(Clone, Debug, PartialEq)]
pub struct WeaponShot {
  pub weapon: ObjectId,
  pub owner: ObjectId,
  /// The round's ammo section.
  pub ammo: String,
  /// Radians.
  pub dispersion: f32,
  /// Metres a second.
  pub speed: f32,
  pub power: f32,
  pub impulse: f32,
  /// Metres.
  pub range: f32,
  pub armor_piercing: f32,
  pub pellets: u32,
  pub is_ricochet_allowed: bool,
}
