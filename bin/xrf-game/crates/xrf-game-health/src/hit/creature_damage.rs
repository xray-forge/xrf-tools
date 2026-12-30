use xrf_game_contract::Hit;

use crate::hit::creature_harm::CreatureHarm;
use crate::hit::hit_target_state::HitTargetState;

/// Hit that a creature took, with its effect.
#[derive(Clone, Debug, PartialEq)]
pub struct CreatureDamage {
  pub hit: Hit,
  /// Effect of the hit as it was weighed. `target_state` says how much of it the creature took.
  pub harm: CreatureHarm,
  pub target_state: HitTargetState,
  /// Size of the wound it opened or added (`AddWound`), 0 for a creature already dead.
  pub wound: f32,
  /// Health of the creature after the whole step, which its last chance or a time without harm may have spared.
  pub health: f32,
}
