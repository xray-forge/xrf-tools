use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_game_contract::EntityReferences;
use xrf_game_definition::{DefinitionLoader, DefinitionReference};
use xrf_game_objects::EntityName;
use xrf_physics::PhysicsWorld;

use crate::explosion::explosion::Explosion;
use crate::explosion::explosion_definition::ExplosionDefinition;
use crate::explosion::explosion_error::ExplosionError;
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

  /// Returns the name of the sound of every explosion that has one. A sound named several times is repeated.
  pub fn list_sounds(&self) -> impl Iterator<Item = &str> {
    self
      .explosions
      .values()
      .filter_map(|explosion| explosion.sound.as_ref())
      .map(DefinitionReference::get_name)
  }

  /// Checks that `explosion` can go off.
  ///
  /// # Errors
  ///
  /// Returns an error for an entity that does not explode and for a position where no body can be.
  pub fn ensure_explodes(&self, explosion: &Explosion) -> Result<(), ExplosionError> {
    let Explosion { entity, position, .. } = explosion;

    if self.get(entity).is_none() {
      return Err(ExplosionError::NoExplosion { entity: entity.clone() });
    }

    if !PhysicsWorld::is_in_frame(*position) {
      return Err(ExplosionError::OutsidePhysics { position: *position });
    }

    Ok(())
  }

  /// Returns the explosion of `entity`, or `None` for one that does not explode.
  pub fn get(&self, entity: &EntityName) -> Option<&ExplosionDefinition> {
    self.explosions.get(entity)
  }
}
