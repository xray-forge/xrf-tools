use std::sync::Arc;

use serde::Serialize;

use crate::definition::creature_health_definition::CreatureHealthDefinition;
use crate::definition::hit_immunities::HitImmunities;

/// What weighs a creature's hits by its definition, shared by every creature naming the same.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct DefinedCreature {
  pub health: Arc<CreatureHealthDefinition>,
  pub immunities: Arc<HitImmunities>,
}
