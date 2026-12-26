use std::sync::Arc;

use serde::Serialize;

use crate::config::rank_immunity::RankImmunity;
use crate::definition::armor_definition::ArmorDefinition;
use crate::definition::armor_definitions::ArmorDefinitions;
use crate::definition::defined_creature::DefinedCreature;
use crate::definition::defined_creatures::DefinedCreatures;

/// Configs that weigh the hits of a game: the creatures, the rank factors of stalkers, and the outfits and helmets.
#[derive(Clone, Debug, Default, Serialize)]
pub struct HealthConfigs {
  creatures: Arc<DefinedCreatures>,
  ranks: RankImmunity,
  armors: Arc<ArmorDefinitions>,
}

impl HealthConfigs {
  pub fn new(creatures: Arc<DefinedCreatures>, ranks: RankImmunity, armors: Arc<ArmorDefinitions>) -> Self {
    Self {
      creatures,
      ranks,
      armors,
    }
  }

  /// Returns the armour of an outfit or helmet of `section`, or `None` for any other section.
  pub fn get_armor(&self, section: &str) -> Option<&ArmorDefinition> {
    self.armors.get(section)
  }

  /// Returns the creature of `section`, or `None` for any other section.
  pub fn get(&self, section: &str) -> Option<&DefinedCreature> {
    self.creatures.get(section)
  }

  /// Returns the rank factors on the hits stalkers take.
  pub fn get_ranks(&self) -> &RankImmunity {
    &self.ranks
  }
}
