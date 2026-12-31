use std::mem;

use xrf_game_contract::SoundKind;
use xrf_game_serialization::StateSerialize;

/// Sense a stimulus came by. Each kind of sound is separate, so a step never replaces a shot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, StateSerialize)]
pub enum Sense {
  /// Hit by the subject (`CHitMemoryManager`).
  #[state(tag = 0)]
  Hit,
  /// Sound made by the subject (`CSoundMemoryManager`).
  #[state(tag = 1)]
  Sound(SoundKind),
}

impl Sense {
  /// Returns the name that developer tools print and the bridge returns.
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
      Self::Sound(SoundKind::Explosion) => "explosion",
      Self::Sound(SoundKind::WeaponStrike) => "weaponStrike",
    }
  }

  /// Returns whether both senses count toward one cap: two hits, or two sounds of any kind.
  pub(crate) fn shares_cap(self, other: Self) -> bool {
    mem::discriminant(&self) == mem::discriminant(&other)
  }
}
