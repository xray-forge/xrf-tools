use xrf_game_contract::{CreatureType, MovementHeading};
use xrf_game_movement::CreatureFacing;
use xrf_game_objects::{EntityName, ObjectId, ObjectPlace};
use xrf_math::glam::Vec3;

use crate::api::game_object_api::GameObjectApi;

impl GameObjectApi<'_> {
  /// Creates an item of `entity` at `position` on the subject's level and graph vertices (`alife():create`).
  ///
  /// The id and record exist at once; the item rows follow and the item comes online when the yield ends. Returns
  /// `None` for an entity that is no item, or when the registry is out of ids.
  pub fn create(&mut self, entity: &EntityName, position: Vec3) -> Option<ObjectId> {
    self.context.inventory.items.get(entity)?;

    let standing: Option<ObjectPlace> = self.context.objects.get_place(self.get_subject());
    let id: ObjectId = self.context.objects.create_in_play(
      entity,
      ObjectPlace {
        position,
        direction: Vec3::ZERO,
        level: standing.and_then(|place| place.level),
        game_vertex: standing.and_then(|place| place.game_vertex),
      },
    )?;

    self.created.push(id);

    Some(id)
  }

  /// Returns the type of creature `id`; `None` for an object that does not exist or is no creature.
  pub(crate) fn get_creature_type(&self, id: ObjectId) -> Option<CreatureType> {
    self.context.creature_types.find(self.context.objects, id)
  }

  /// Returns the heading that creature `id` faces.
  pub(crate) fn get_heading(&self, id: ObjectId) -> MovementHeading {
    CreatureFacing::get_heading(
      self.context.movement.intents.get(id),
      self.context.movement.character_bodies.get(id),
      self.context.objects.get_place(id),
    )
  }
}
