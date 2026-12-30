use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_game_contract::EntityReferences;
use xrf_game_definition::DefinitionLoader;
use xrf_game_objects::EntityName;

use crate::blast::blast_definition::BlastDefinition;
use crate::blast::blast_kind::BlastKind;

/// Blast of every entity that explodes, such as grenades, barrels and gas tanks.
#[derive(Clone, Debug, Default, Serialize)]
#[serde(transparent)]
pub struct BlastDefinitions {
  blasts: BTreeMap<EntityName, BlastDefinition>,
}

impl BlastDefinitions {
  /// Reads every blast of `loader`, by the entities that refer to them in `references`.
  pub fn read(loader: &mut DefinitionLoader, references: &EntityReferences<BlastKind>) -> Self {
    let blasts: BTreeMap<String, BlastDefinition> = loader.read();

    references.check_used(loader, &blasts);

    Self {
      blasts: references.key_by_entity(&blasts),
    }
  }

  /// Returns the blast of `entity`, or `None` for one that does not explode.
  pub fn get(&self, entity: &EntityName) -> Option<&BlastDefinition> {
    self.blasts.get(entity)
  }
}
