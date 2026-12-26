use std::sync::Arc;

use serde::Serialize;

use crate::config::rank_immunity::RankImmunity;
use crate::definition::armor_definition::ArmorDefinition;
use crate::definition::armor_definitions::ArmorDefinitions;
use crate::definition::defined_creature::DefinedCreature;
use crate::definition::defined_creatures::DefinedCreatures;

/// What weighs every hit of a game: what each creature gives its own, the factor stalkers take hits by for their rank,
/// and what every outfit and helmet gives the hits on its wearer.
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

  /// Returns what an outfit or helmet of `section` gives the hits on its wearer; `None` for a section that is neither.
  pub fn get_armor(&self, section: &str) -> Option<&ArmorDefinition> {
    self.armors.get(section)
  }

  /// Returns what creature section `section` gives its hits; `None` for a section that is no creature's.
  pub fn get(&self, section: &str) -> Option<&DefinedCreature> {
    self.creatures.get(section)
  }

  /// Returns the factors stalkers take hits by for their rank.
  pub fn get_ranks(&self) -> &RankImmunity {
    &self.ranks
  }
}
