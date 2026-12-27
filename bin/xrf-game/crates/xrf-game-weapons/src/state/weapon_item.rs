use xrf_game_serialization::StateSerialize;

/// Fire mode and jam of an online firearm, which the registry does not keep. Both start afresh when the firearm comes
/// online again, as in X-Ray's `CWeaponMagazined::Load` and `CWeapon::SetDefaults`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, StateSerialize)]
pub struct WeaponItem {
  /// Index into the config's `fire_modes` (`m_iCurFireMode`).
  pub fire_mode: u8,
  /// Whether the weapon is jammed until a reload clears it (`bMisfire`).
  pub is_misfired: bool,
}
