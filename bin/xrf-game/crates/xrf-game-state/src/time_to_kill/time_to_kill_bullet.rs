use xrf_game_contract::DamageTypeId;

/// Bullet as a target takes it. Rounds whose bullets are alike share one, so that a target weighs it once.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TimeToKillBullet {
  pub(crate) damage_type: DamageTypeId,
  /// Power of the bullet as it leaves the gun.
  pub(crate) power: f32,
  pub(crate) armor_piercing: f32,
}
