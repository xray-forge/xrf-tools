use std::sync::Arc;

use serde::Serialize;

use crate::definition::armor_definition::ArmorDefinition;
use crate::definition::hit_immunities::HitImmunities;

/// Visual as it weighs the hits of a stalker that wears it, with the definitions it shares with every visual that names
/// them.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct DefinedVisual {
  pub immunities: Option<Arc<HitImmunities>>,
  pub armor: Option<Arc<ArmorDefinition>>,
}
