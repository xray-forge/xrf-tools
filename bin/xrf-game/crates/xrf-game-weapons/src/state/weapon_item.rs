use xrf_game_serialization::StateSerialize;

/// Fire mode, jam and attack of an online firearm, which the registry does not keep. All start afresh when the firearm
/// comes online again, as in X-Ray's `CWeaponMagazined::Load` and `CWeapon::SetDefaults`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, StateSerialize)]
pub struct WeaponItem {
  /// Index into the config's `fire_modes` (`m_iCurFireMode`).
  pub fire_mode: u8,
  /// Whether the weapon is jammed until a reload clears it (`bMisfire`).
  pub is_misfired: bool,
  /// Whether the weapon was last in its second attack, which it is drawn with again (`m_bGrenadeMode`).
  pub is_secondary: bool,
}
