use serde::Serialize;
use xrf_game_definition::Definition;

use crate::monster::attack_reach::AttackReach;
use crate::monster::strike_hit::StrikeHit;

/// One way a monster strikes. xray16: `SAAParam`.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct MonsterStrike {
  /// Whether it is made on the run alone, as a boar's charge; else standing or walking.
  #[field(default = false)]
  pub is_running: bool,
  /// What it does to its target.
  pub hit: StrikeHit,
  /// Where it finds its target.
  pub reach: AttackReach,
}
