use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_game_contract::{BoneGroupCheck, EntityReferences};
use xrf_game_definition::DefinitionLoader;
use xrf_game_objects::EntityName;

use crate::definition::armor_definition::ArmorDefinition;
use crate::definition::armor_kind::ArmorKind;

/// Outfits and helmets of a game by entity, read once with its definitions.
#[derive(Clone, Debug, Default, Serialize)]
#[serde(transparent)]
pub struct ArmorDefinitions {
  armors: BTreeMap<EntityName, ArmorDefinition>,
}

impl ArmorDefinitions {
  /// Reads every armour of `loader`. `references` are those of the entities.
  ///
  /// Reports a failure for a plate over no bone, and for a bone under two plates.
  pub fn read(loader: &mut DefinitionLoader, references: &EntityReferences<ArmorKind>) -> Self {
    let armors: BTreeMap<String, ArmorDefinition> = loader.read::<ArmorDefinition>();

    for (name, armor) in &armors {
      BoneGroupCheck {
        name,
        path: "bullets.plates",
      }
      .run::<ArmorDefinition>(loader, armor.bullets.plates.iter().map(|plate| plate.bones.as_slice()));
    }

    references.check_used(loader, &armors);

    Self {
      armors: references.key_by_entity(&armors),
    }
  }

  /// Returns the armour of `entity`, or `None` for an entity that is no outfit or helmet.
  pub fn get(&self, entity: &EntityName) -> Option<&ArmorDefinition> {
    self.armors.get(entity)
  }

  /// Returns the entity of every armour.
  pub fn list_entities(&self) -> impl Iterator<Item = &EntityName> {
    self.armors.keys()
  }
}
