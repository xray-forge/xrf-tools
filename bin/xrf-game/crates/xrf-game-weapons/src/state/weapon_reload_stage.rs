use xrf_game_objects::Archived;

/// Where a shotgun's shell-by-shell reload stands, `CWeaponShotgun::m_sub_state`.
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
  /// Closing an action opened empty, where the section asks for it (`eSubstateReloadInProcessEmptyEnd`).
  #[archived(tag = 3)]
  CloseEmpty,
}
