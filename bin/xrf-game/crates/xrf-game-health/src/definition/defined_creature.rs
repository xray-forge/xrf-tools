use std::sync::Arc;

use serde::Serialize;

use crate::definition::creature_health_definition::CreatureHealthDefinition;
use crate::definition::hit_immunities::HitImmunities;

/// Definitions that weigh the hits of a creature, shared by every creature that names them.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct DefinedCreature {
  pub health: Arc<CreatureHealthDefinition>,
  pub immunities: Arc<HitImmunities>,
}
