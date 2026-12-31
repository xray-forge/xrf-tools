use xrf_game_serialization::StateSerialize;

use crate::state::weapon_attack::WeaponAttack;

/// Strike that the weapon in hand makes, from the pull until its motions end.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, StateSerialize)]
pub struct WeaponHandStrike {
  /// Attack that strikes. It may be the second one, which a weapon strikes with without switching to it.
  pub attack: WeaponAttack,
  /// Whether it has landed, and only its motions still play to their end.
  pub has_landed: bool,
}
