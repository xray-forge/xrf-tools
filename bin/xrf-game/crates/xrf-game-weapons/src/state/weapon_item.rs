use xrf_game_archive::Archived;

/// What a firearm keeps of its own while online beyond the registry's row, as its client object holds it: the fire mode
/// and a jam. Both start afresh when it comes online again, as `CWeaponMagazined::Load` and `CWeapon::SetDefaults` set
/// them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Archived)]
pub struct WeaponItem {
  /// Index into its `fire_modes` (`m_iCurFireMode`).
  pub fire_mode: u8,
  /// Jammed until a reload clears it (`bMisfire`).
  pub is_misfired: bool,
}
