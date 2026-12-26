use xrf_game_archive::Archived;

/// Stage of a shotgun's reload by single cartridges, X-Ray's `CWeaponShotgun::m_sub_state`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Archived)]
pub enum WeaponReloadStage {
  /// Opening the action (`eSubstateReloadBegin`).
  #[archived(tag = 0)]
  #[default]
  Open,
  /// Adding a cartridge (`eSubstateReloadInProcess`).
  #[archived(tag = 1)]
  AddCartridge,
  /// Closing the action (`eSubstateReloadEnd`).
  #[archived(tag = 2)]
  Close,
  /// Closing an action opened empty after its first cartridge (`eSubstateReloadInProcessEmptyEnd`). The reload then
  /// opens it again for the rest.
  #[archived(tag = 3)]
  CloseEmpty,
}
