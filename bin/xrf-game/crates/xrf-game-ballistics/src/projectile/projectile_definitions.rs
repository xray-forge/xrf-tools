use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_game_contract::EntityReferences;
use xrf_game_definition::DefinitionLoader;
use xrf_game_objects::EntityName;

use crate::projectile::projectile_definition::ProjectileDefinition;
use crate::projectile::projectile_kind::ProjectileKind;

/// Flight of every entity that can be thrown or launched, such as grenades and rockets.
#[derive(Clone, Debug, Default, Serialize)]
#[serde(transparent)]
pub struct ProjectileDefinitions {
  projectiles: BTreeMap<EntityName, ProjectileDefinition>,
}

impl ProjectileDefinitions {
  /// Reads every projectile of `loader`, by the entities that refer to them in `references`.
  ///
  /// Reports a failure for each one whose fuse has neither a time nor a contact, as it would never end.
  pub fn read(loader: &mut DefinitionLoader, references: &EntityReferences<ProjectileKind>) -> Self {
    let projectiles: BTreeMap<String, ProjectileDefinition> = loader.read();

    for (name, projectile) in &projectiles {
      if projectile.fuse.time.is_none() && !projectile.fuse.on_contact {
        loader
          .push_definition_failure::<ProjectileDefinition>(name, "has a fuse of no time or contact, so it never ends");
      }
    }

    references.check_used(loader, &projectiles);

    Self {
      projectiles: references.key_by_entity(&projectiles),
    }
  }

  /// Iterates over the flight of every entity that has one.
  pub fn iter(&self) -> impl Iterator<Item = &ProjectileDefinition> {
    self.projectiles.values()
  }

  /// Returns the flight of `entity`, or `None` for one that nobody throws.
  pub fn get(&self, entity: &EntityName) -> Option<&ProjectileDefinition> {
    self.projectiles.get(entity)
  }
}
