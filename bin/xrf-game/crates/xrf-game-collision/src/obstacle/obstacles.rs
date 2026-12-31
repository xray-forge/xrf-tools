use std::sync::Arc;

use xrf_collections::{BTreeMap, HashSet};
use xrf_game_objects::{EntityName, ObjectId, ObjectRecord, ObjectRegistry, ObjectVisual};
use xrf_math::glam::Vec3;
use xrf_physics::{CharacterControllerSettings, ObstacleId, ObstacleShape, PhysicsWorld, StillBody};

use crate::creature::creature_shape::CreatureShape;
use crate::creature::creature_shapes::CreatureShapes;
use crate::obstacle::obstacle_entry::ObstacleEntry;
use crate::obstacle::obstacle_form::ObstacleForm;
use crate::obstacle::obstacle_stand::ObstacleStand;
use crate::obstacle::obstacles_context::ObstaclesContext;
use crate::shell::shell_cache::ShellCache;

/// Obstacles the player collides with besides the level, synced from the object registry before anything moves each
/// step.
///
/// A living creature is a kinematic capsule. An item or a solid prop that nothing holds is a static body in its
/// visual's shell. The player, the dead, those knocked down, held items and what flies or falls are not obstacles.
///
/// The bodies live in the level's physics, which no save or digest holds, so they always follow from the registry
/// alone.
#[derive(Debug, Default)]
pub struct Obstacles {
  /// Obstacle entries in id order, so bodies are made and removed in an order that does not depend on earlier steps.
  entries: BTreeMap<ObjectId, ObstacleEntry>,
  /// Number of syncs run, which marks each entry found standing.
  sweeps: u64,
}

impl Obstacles {
  /// Returns the character creature `id` is launched as, passing through its own obstacle, or `None` for one without a
  /// form.
  pub fn find_character(
    &self,
    creatures: &CreatureShapes,
    objects: &ObjectRegistry,
    id: ObjectId,
  ) -> Option<CharacterControllerSettings> {
    let shape: &CreatureShape = creatures.find(&objects.get_records().get(id)?.entity)?;

    Some(shape.to_character(self.find(id).and_then(|entry| entry.obstacle)))
  }

  /// Matches the obstacles to the online objects, in id order.
  ///
  /// Creates missing bodies, rebuilds those whose form changed, moves those that moved, and removes those whose object
  /// went offline, was taken or died. A visual without a shell or a body the world refuses is retried only when the
  /// object's form or place changes.
  pub fn sync(&mut self, context: ObstaclesContext<'_>) {
    let ObstaclesContext {
      objects,
      player,
      is_passable,
      shells,
      creatures,
      solids,
      physics,
    } = context;

    self.sweeps += 1;

    let sweep: u64 = self.sweeps;

    for (id, _) in objects.get_online().iter() {
      let Some(stand) = Self::find_stand(id, objects, creatures, solids) else {
        continue;
      };

      if id == player || is_passable(id) {
        continue;
      }

      match self.entries.get_mut(&id) {
        Some(entry) if stand.is_stood_by(entry) => entry.swept = sweep,
        Some(entry) if stand.is_form_of(&entry.form) && entry.obstacle.is_some() => {
          entry.position = stand.get_position();
          entry.direction = stand.get_direction();
          entry.swept = sweep;

          if let Some(obstacle) = entry.obstacle
            && let Err(error) = physics.place_obstacle(obstacle, stand.find_place())
          {
            log::warn!("Object {id} stands as no obstacle where it moved: {error}");
            Self::remove(physics, id, entry.obstacle.take());
          }
        }
        entry => {
          if let Some(entry) = entry {
            Self::remove(physics, id, entry.obstacle.take());
          }

          let shape: Option<ObstacleShape> = stand.find_shape(shells, creatures);
          let obstacle: Option<ObstacleId> = shape
            .as_ref()
            .and_then(|shape| Self::create(physics, id, &stand, shape));

          self.entries.insert(
            id,
            ObstacleEntry {
              form: stand.to_form(),
              position: stand.get_position(),
              direction: stand.get_direction(),
              shape: obstacle.and(shape),
              obstacle,
              swept: sweep,
            },
          );
        }
      }
    }

    self.entries.retain(|id, entry| {
      let is_standing: bool = entry.swept == sweep;

      if !is_standing {
        Self::remove(physics, *id, entry.obstacle.take());
      }

      is_standing
    });
  }

  /// Removes every obstacle from `physics`, before a load replaces the registry. The next sync makes them anew in id
  /// order.
  pub fn release(&mut self, physics: &mut PhysicsWorld) {
    for (id, mut entry) in std::mem::take(&mut self.entries) {
      Self::remove(physics, id, entry.obstacle.take());
    }
  }

  /// Reads the shell of every online prop's visual into `shells` on the current thread pool, so the first steps read
  /// none.
  pub fn prefetch(objects: &ObjectRegistry, solids: &HashSet<EntityName>, shells: &mut ShellCache) {
    shells.prefetch(
      objects
        .get_online()
        .iter()
        .filter_map(|(id, _)| Self::find_prop_visual(id, objects, solids))
        .map(|visual| &**visual),
    );
  }

  /// Returns the obstacle of object `id`, or `None` for one that is no obstacle.
  pub fn find(&self, id: ObjectId) -> Option<&ObstacleEntry> {
    self.entries.get(&id)
  }

  /// Returns the bodies within `reach` metres of any of `centers`, in id order.
  pub fn list_near(&self, centers: &[Vec3], reach: f32) -> Vec<StillBody<'_>> {
    self
      .iter_bodies_near(centers, reach, |_| true)
      .map(|(_, body)| body)
      .collect()
  }

  /// Returns the props within `reach` metres of any of `centers` with their bodies, in id order: those of
  /// [`Self::list_near`] without the creatures.
  pub fn list_props_near(&self, centers: &[Vec3], reach: f32) -> Vec<(ObjectId, StillBody<'_>)> {
    self
      .iter_bodies_near(centers, reach, |entry| matches!(entry.form, ObstacleForm::Prop { .. }))
      .collect()
  }

  /// Iterates the obstacles `is_listed` within `reach` metres of any of `centers` with their bodies, in id order.
  fn iter_bodies_near(
    &self,
    centers: &[Vec3],
    reach: f32,
    is_listed: impl Fn(&ObstacleEntry) -> bool,
  ) -> impl Iterator<Item = (ObjectId, StillBody<'_>)> {
    self
      .entries
      .iter()
      // By distance first, as a body's turn takes far longer to find.
      .filter(move |(_, entry)| {
        is_listed(entry)
          && entry.shape.as_ref().is_some_and(|shape| {
            let near: f32 = reach + shape.get_reach();

            centers
              .iter()
              .any(|center| center.distance_squared(entry.position) <= near * near)
          })
      })
      .filter_map(|(id, entry)| Some((*id, entry.find_body()?)))
  }

  /// Returns the number of objects with a body in the world.
  pub fn count(&self) -> usize {
    self.entries.values().filter(|entry| entry.obstacle.is_some()).count()
  }

  /// Returns the form and place of online object `id` now, or `None` for one that is no obstacle: neither a prop nor a
  /// living creature whose entity has a form.
  fn find_stand<'a>(
    id: ObjectId,
    objects: &'a ObjectRegistry,
    creatures: &CreatureShapes,
    solids: &HashSet<EntityName>,
  ) -> Option<ObstacleStand<'a>> {
    let record: &ObjectRecord = objects.get_records().get(id)?;

    if let Some(creature) = objects.get_creatures().get(id) {
      return (creature.is_alive() && creatures.find(&record.entity).is_some()).then_some(ObstacleStand::Creature {
        entity: &record.entity,
        position: record.position,
      });
    }

    Some(ObstacleStand::Prop {
      visual: Self::find_prop_visual(id, objects, solids)?,
      position: record.position,
      direction: record.direction,
    })
  }

  /// Returns the visual of object `id` when it is a prop, online or not: an item or an object of one of the entities
  /// `solids` that nothing holds.
  pub fn find_prop_visual<'a>(
    id: ObjectId,
    objects: &'a ObjectRegistry,
    solids: &HashSet<EntityName>,
  ) -> Option<&'a Arc<str>> {
    if objects.get_parent(id).is_some() || objects.get_creatures().get(id).is_some() {
      return None;
    }

    // Most objects have no visual, so it is asked for before the entity.
    let visual: &ObjectVisual = objects.get_visuals().get(id)?;
    let is_prop: bool =
      objects.get_items().get(id).is_some() || solids.contains(&objects.get_records().get(id)?.entity);

    is_prop.then_some(&visual.name)
  }

  /// Creates the body of object `id` where `stand` places it, or logs why the world refuses it and returns `None`.
  fn create(
    physics: &mut PhysicsWorld,
    id: ObjectId,
    stand: &ObstacleStand<'_>,
    shape: &ObstacleShape,
  ) -> Option<ObstacleId> {
    physics
      .create_obstacle(shape, stand.get_motion(), stand.find_place())
      .inspect_err(|error| log::warn!("Object {id} stands as no obstacle: {error}"))
      .ok()
  }

  /// Removes the body of object `id`, if it has one.
  fn remove(physics: &mut PhysicsWorld, id: ObjectId, obstacle: Option<ObstacleId>) {
    if let Some(obstacle) = obstacle
      && let Err(error) = physics.remove_obstacle(obstacle)
    {
      log::warn!("Object {id}'s obstacle does not leave the world: {error}");
    }
  }
}
