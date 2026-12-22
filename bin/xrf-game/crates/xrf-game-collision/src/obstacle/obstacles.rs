use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry};
use xrf_math::glam::Vec3;
use xrf_physics::{CharacterControllerSettings, ObstacleId, ObstacleShape, PhysicsWorld, StillBody};
use xrf_spawn::ClsId;

use crate::creature::creature_shape::CreatureShape;
use crate::creature::creature_shapes::CreatureShapes;
use crate::obstacle::obstacle_entry::ObstacleEntry;
use crate::obstacle::obstacle_stand::ObstacleStand;
use crate::obstacle::obstacles_context::ObstaclesContext;
use crate::shell::shell_cache::ShellCache;

/// What the player collides with besides the level: an obstacle for every online object that holds a body in X-Ray,
/// followed from the registry each step before anything moves. A living creature stands in its section's character
/// form where it stands, moved as it moves; an item or a prop of a shell-holding class, held by none, stands still in
/// its visual's shell where its record puts it. The player, the dead, those knocked down, held items and objects of no
/// such class stand as nothing. The bodies live in the level's physics, which no save or digest holds, so they are what
/// the registry makes them on every step of every run, a loaded one included.
#[derive(Debug, Default)]
pub struct Obstacles {
  /// Every object standing as an obstacle, in id order, so bodies are made and removed in an order no step's history
  /// changes.
  entries: BTreeMap<ObjectId, ObstacleEntry>,
  /// Syncs run, marking each entry found standing.
  sweeps: u64,
}

impl Obstacles {
  /// Classes other than items whose objects hold a physics shell in X-Ray (`CPhysicsShellHolder`): physics,
  /// destroyable, breakable and skeleton objects, hanging lamps, cars, helicopters, mounted guns and search lights;
  /// and inventory boxes, which X-Ray leaves without one (owner: the player stops at a box it sees).
  const PROP_CLASSES: &'static [ClsId] = &[
    ClsId::OPhysS,
    ClsId::ODstrS,
    ClsId::OBrkbl,
    ClsId::PSkelet,
    ClsId::SoHLamp,
    ClsId::ScrptCar,
    ClsId::CHlcpS,
    ClsId::WSTMGun,
    ClsId::OSearch,
    ClsId::SInvBox,
  ];

  /// Returns the character creature `id` leaves the ground as: its section's form among `creatures`, passing through
  /// the obstacle it stands as to others; `None` for one of no form.
  pub fn find_character(
    &self,
    creatures: &CreatureShapes,
    objects: &ObjectRegistry,
    id: ObjectId,
  ) -> Option<CharacterControllerSettings> {
    let shape: &CreatureShape = creatures.find(&objects.get_records().get(id)?.section)?;

    Some(shape.to_character(self.find(id).and_then(|entry| entry.obstacle)))
  }

  /// Makes the obstacles what the registry stands now, in id order: makes those missing, makes again those whose form
  /// changed, places again those that moved, and sweeps those whose object went offline, was taken or died. An object
  /// standing as it did costs a few lookups and no allocation. A shell that gives none or a body the world refuses
  /// stands as nothing until the object's form or place changes.
  pub fn sync(&mut self, context: ObstaclesContext<'_>) {
    let ObstaclesContext {
      objects,
      player,
      is_fallen,
      shells,
      creatures,
      physics,
    } = context;

    self.sweeps += 1;

    let sweep: u64 = self.sweeps;

    for (id, _) in objects.get_online().iter() {
      let Some(stand) = Self::find_stand(id, objects, creatures) else {
        continue;
      };

      if id == player || is_fallen(id) {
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

  /// Takes every obstacle out of `physics`, as a load does before replacing the registry they stand for, so the next
  /// sync makes them all anew in id order, whatever stood before.
  pub fn release(&mut self, physics: &mut PhysicsWorld) {
    for (id, mut entry) in std::mem::take(&mut self.entries) {
      Self::remove(physics, id, entry.obstacle.take());
    }
  }

  /// Reads the shell of every visual an online prop of `objects` wears into `shells`, at once on the current thread
  /// pool, as a game opens, so its first steps read none.
  pub fn prefetch(objects: &ObjectRegistry, shells: &mut ShellCache) {
    shells.prefetch(
      objects
        .get_online()
        .iter()
        .filter_map(|(id, _)| Self::find_prop_visual(id, objects))
        .map(|visual| &**visual),
    );
  }

  /// Returns what object `id` stands as; `None` for one standing as nothing.
  pub fn find(&self, id: ObjectId) -> Option<&ObstacleEntry> {
    self.entries.get(&id)
  }

  /// Returns the bodies standing within `reach` metres of any of `centers`, in id order.
  pub fn list_near(&self, centers: &[Vec3], reach: f32) -> Vec<StillBody<'_>> {
    self
      .entries
      .values()
      .filter_map(ObstacleEntry::find_body)
      .filter(|body| {
        let near: f32 = reach + body.shape.get_reach();

        centers
          .iter()
          .any(|center| center.distance_squared(body.place.position) <= near * near)
      })
      .collect()
  }

  /// Returns how many objects stand as a body in the world.
  pub fn count(&self) -> usize {
    self.entries.values().filter(|entry| entry.obstacle.is_some()).count()
  }

  /// What online object `id` stands as now; `None` for one standing as nothing: a creature dead or of a section with
  /// no form, or an object that is no prop.
  fn find_stand<'a>(
    id: ObjectId,
    objects: &'a ObjectRegistry,
    creatures: &CreatureShapes,
  ) -> Option<ObstacleStand<'a>> {
    let record: &ObjectRecord = objects.get_records().get(id)?;

    if let Some(creature) = objects.get_creatures().get(id) {
      return (creature.is_alive() && creatures.find(&record.section).is_some()).then_some(ObstacleStand::Creature {
        section: &record.section,
        position: record.position,
      });
    }

    Some(ObstacleStand::Prop {
      visual: Self::find_prop_visual(id, objects)?,
      position: record.position,
      direction: record.direction,
    })
  }

  /// The visual object `id` stands in as a prop, online or not: an item or an object of a shell-holding class, held by
  /// none, wearing one; `None` for any other.
  pub fn find_prop_visual(id: ObjectId, objects: &ObjectRegistry) -> Option<&Arc<str>> {
    if objects.get_parent(id).is_some() || objects.get_creatures().get(id).is_some() {
      return None;
    }

    let record: &ObjectRecord = objects.get_records().get(id)?;
    let is_prop: bool = objects.get_items().get(id).is_some() || Self::PROP_CLASSES.contains(&record.class);

    is_prop
      .then(|| objects.get_visuals().get(id))
      .flatten()
      .map(|visual| &visual.name)
  }

  /// Makes object `id`'s body of `shape` as `stand` places it; `None`, said once, when the world refuses it.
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

  /// Removes object `id`'s body, if it has one.
  fn remove(physics: &mut PhysicsWorld, id: ObjectId, obstacle: Option<ObstacleId>) {
    if let Some(obstacle) = obstacle
      && let Err(error) = physics.remove_obstacle(obstacle)
    {
      log::warn!("Object {id}'s obstacle does not leave the world: {error}");
    }
  }
}
