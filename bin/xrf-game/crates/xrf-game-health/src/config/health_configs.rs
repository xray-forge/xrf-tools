use std::sync::Arc;

use serde::Serialize;
use xrf_game_objects::EntityName;

use crate::config::rank_immunity::RankImmunity;
use crate::damage::damage_rules::DamageRules;
use crate::definition::armor_definition::ArmorDefinition;
use crate::definition::armor_definitions::ArmorDefinitions;
use crate::definition::defined_creature::DefinedCreature;
use crate::definition::defined_creatures::DefinedCreatures;
use crate::definition::defined_visual::DefinedVisual;
use crate::definition::defined_visuals::DefinedVisuals;

/// Configs that weigh the hits of a game: the damage types, the creatures, the visuals and rank factors of stalkers,
/// and the outfits and helmets.
#[derive(Clone, Debug, Default, Serialize)]
pub struct HealthConfigs {
  rules: DamageRules,
  creatures: Arc<DefinedCreatures>,
  visuals: Arc<DefinedVisuals>,
  ranks: RankImmunity,
  armors: Arc<ArmorDefinitions>,
}

impl HealthConfigs {
  pub fn new(
    rules: DamageRules,
    creatures: Arc<DefinedCreatures>,
    visuals: Arc<DefinedVisuals>,
    ranks: RankImmunity,
    armors: Arc<ArmorDefinitions>,
  ) -> Self {
    Self {
      rules,
      creatures,
      visuals,
      ranks,
      armors,
    }
  }

  /// Returns the rules of the game's damage types.
  pub fn get_rules(&self) -> &DamageRules {
    &self.rules
  }

  /// Returns the armour of an outfit or helmet of `entity`, or `None` for any other entity.
  pub fn get_armor(&self, entity: &EntityName) -> Option<&ArmorDefinition> {
    self.armors.get(entity)
  }

  /// Returns the creature of `entity`, or `None` for any other entity.
  pub fn get(&self, entity: &EntityName) -> Option<&DefinedCreature> {
    self.creatures.get(entity)
  }

  /// Returns what `visual` gives a stalker that wears it, or `None` for one that gives nothing.
  pub fn get_visual(&self, visual: &str) -> Option<&DefinedVisual> {
    self.visuals.get(visual)
  }

  /// Returns the rank factors on the hits stalkers take.
  pub fn get_ranks(&self) -> &RankImmunity {
    &self.ranks
  }
}
