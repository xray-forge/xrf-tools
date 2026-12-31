use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_game_contract::EntityReferences;
use xrf_game_definition::DefinitionLoader;
use xrf_game_objects::EntityName;

use crate::explosion::explosion_definition::ExplosionDefinition;
use crate::explosion::explosion_kind::ExplosionKind;

/// Explosion of every entity that has one, such as grenades, barrels and gas tanks.
#[derive(Clone, Debug, Default, Serialize)]
#[serde(transparent)]
pub struct ExplosionDefinitions {
  explosions: BTreeMap<EntityName, ExplosionDefinition>,
}

impl ExplosionDefinitions {
  /// Reads every explosion of `loader`, by the entities that refer to them in `references`.
  ///
  /// Reports a failure for each one with neither a blast nor fragments.
  pub fn read(loader: &mut DefinitionLoader, references: &EntityReferences<ExplosionKind>) -> Self {
    let explosions: BTreeMap<String, ExplosionDefinition> = loader.read();

    for (name, explosion) in &explosions {
      if explosion.blast.is_none() && explosion.fragments.is_none() {
        loader.push_definition_failure::<ExplosionDefinition>(
          name,
          "has neither a blast nor fragments, so it does nothing",
        );
      }
    }

    references.check_used(loader, &explosions);

    Self {
      explosions: references.key_by_entity(&explosions),
    }
  }

  /// Returns the explosion of `entity`, or `None` for one that does not explode.
  pub fn get(&self, entity: &EntityName) -> Option<&ExplosionDefinition> {
    self.explosions.get(entity)
  }
}
