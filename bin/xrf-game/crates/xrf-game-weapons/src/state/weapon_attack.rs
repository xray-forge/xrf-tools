use xrf_game_objects::ObjectId;
use xrf_game_serialization::StateSerialize;

/// Attack of a drawn weapon that the trigger fires. xray16: `CWeaponMagazinedWGrenade::m_bGrenadeMode`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, StateSerialize)]
pub enum WeaponAttack {
  /// Weapon's own.
  #[default]
  #[state(tag = 0)]
  Primary,
  /// Second attack built into the weapon.
  #[state(tag = 1)]
  BuiltIn,
  /// Second attack of an attachment fitted in the weapon.
  #[state(tag = 2)]
  Fitted(ObjectId),
}
