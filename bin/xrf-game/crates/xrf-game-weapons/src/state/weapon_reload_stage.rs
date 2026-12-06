use xrf_game_objects::{StateDigest, StateHasher};

/// Where a shotgun's shell-by-shell reload stands, `CWeaponShotgun::m_sub_state`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WeaponReloadStage {
  /// Opening the action (`eSubstateReloadBegin`).
  #[default]
  Open,
  /// Adding a cartridge (`eSubstateReloadInProcess`).
  AddCartridge,
  /// Closing the action (`eSubstateReloadEnd`).
  Close,
  /// Closing an action opened empty, where the section asks for it (`eSubstateReloadInProcessEmptyEnd`).
  CloseEmpty,
}

impl StateDigest for WeaponReloadStage {
  fn digest(&self, hasher: &mut StateHasher) {
    let number: u8 = match self {
      Self::Open => 0,
      Self::AddCartridge => 1,
      Self::Close => 2,
      Self::CloseEmpty => 3,
    };

    number.digest(hasher);
  }
}
