use std::mem;

use xrf_game_archive::Archived;
use xrf_game_contract::SoundKind;

/// The sense a creature met a stimulus by, each kind of sound apart, so a step never hides a shot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Archived)]
pub enum Sense {
  /// Struck by the subject (`CHitMemoryManager`).
  #[archived(tag = 0)]
  Hit,
  /// Heard the subject make a sound (`CSoundMemoryManager`).
  #[archived(tag = 1)]
  Sound(SoundKind),
}

impl Sense {
  /// Returns its printed name, which the developer tools show and agents match on.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::Hit => "hit",
      Self::Sound(SoundKind::Step) => "step",
      Self::Sound(SoundKind::Collision) => "collision",
      Self::Sound(SoundKind::WeaponDraw) => "weaponDraw",
      Self::Sound(SoundKind::WeaponHolster) => "weaponHolster",
      Self::Sound(SoundKind::WeaponShot) => "weaponShot",
      Self::Sound(SoundKind::WeaponEmptyClick) => "weaponEmptyClick",
      Self::Sound(SoundKind::WeaponReload) => "weaponReload",
      Self::Sound(SoundKind::ItemUse) => "itemUse",
    }
  }

  /// Returns whether both count toward one cap: two hits, or two sounds of any kind.
  pub(crate) fn shares_cap(self, other: Self) -> bool {
    mem::discriminant(&self) == mem::discriminant(&other)
  }
}
