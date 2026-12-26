use serde::Serialize;
use xrf_game_definition::Definition;

use crate::monster::attack_reach::AttackReach;
use crate::monster::strike_hit::StrikeHit;

/// One strike of a monster, as in X-Ray's `SAAParam`.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct MonsterStrike {
  /// Whether the strike is made only while running, as a boar's charge is; by default it is made only while standing or
  /// walking.
  #[field(default = false)]
  pub is_running: bool,
  /// Hit on the target.
  pub hit: StrikeHit,
  /// Space where the strike hits its target.
  pub reach: AttackReach,
}
