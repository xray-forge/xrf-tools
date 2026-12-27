use xrf_game_serialization::StateSerialize;

/// Stage of a shotgun's reload by single cartridges, X-Ray's `CWeaponShotgun::m_sub_state`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, StateSerialize)]
pub enum WeaponReloadStage {
  /// Opening the action (`eSubstateReloadBegin`).
  #[state(tag = 0)]
  #[default]
  Open,
  /// Adding a cartridge (`eSubstateReloadInProcess`).
  #[state(tag = 1)]
  AddCartridge,
  /// Closing the action (`eSubstateReloadEnd`).
  #[state(tag = 2)]
  Close,
  /// Closing an action opened empty after its first cartridge (`eSubstateReloadInProcessEmptyEnd`). The reload then
  /// opens it again for the rest.
  #[state(tag = 3)]
  CloseEmpty,
}
