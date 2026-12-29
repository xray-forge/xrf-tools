use std::sync::Arc;

use serde::Serialize;
use xrf_game_contract::CreatureType;

use crate::definition::creature_health_definition::CreatureHealthDefinition;
use crate::definition::hit_immunities::HitImmunities;

/// Creature as hits are weighed on it: its type, and the definitions it shares with every creature that names them.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DefinedCreature {
  pub r#type: CreatureType,
  pub health: Arc<CreatureHealthDefinition>,
  pub immunities: Arc<HitImmunities>,
}
