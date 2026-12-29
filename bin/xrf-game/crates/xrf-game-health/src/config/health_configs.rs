use std::sync::Arc;

use serde::Serialize;
use xrf_game_objects::EntityName;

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

  /// Returns the armour of an outfit or helmet of `entity`, or `None` for any other entity.
  pub fn get_armor(&self, entity: &EntityName) -> Option<&ArmorDefinition> {
    self.armors.get(entity)
  }

  /// Returns the creature of `entity`, or `None` for any other entity.
  pub fn get(&self, entity: &EntityName) -> Option<&DefinedCreature> {
    self.creatures.get(entity)
  }

  /// Returns the rank factors on the hits stalkers take.
  pub fn get_ranks(&self) -> &RankImmunity {
    &self.ranks
  }
}
