use xrf_game_objects::{ObjectId, ObjectPlace};
use xrf_math::glam::Vec3;
use xrf_spawn::{AlifeClass, ClsId};

use crate::script::game_object_api::GameObjectApi;

impl GameObjectApi<'_> {
  /// Creates an item of `section` at `position` on the subject's level and graph vertices (`alife():create`): its id
  /// and record exist at once, so the script reads its position in the same call; its item rows join and it comes
  /// online when the yield ends. `None` for a section that makes no item, or a registry out of ids.
  pub fn create(&mut self, section: &str, position: Vec3) -> Option<ObjectId> {
    let class: &ClsId = self.items.get_class(section)?;
    let standing: Option<ObjectPlace> = self.world.objects.get_place(self.get_subject());
    let id: ObjectId = self.world.objects.create_in_play(
      section,
      class,
      ObjectPlace {
        position,
        direction: Vec3::ZERO,
        level: standing.and_then(|place| place.level),
        game_vertex: standing.and_then(|place| place.game_vertex),
        level_vertex: standing.and_then(|place| place.level_vertex),
      },
    )?;

    self.created.push(id);

    Some(id)
  }

  /// Returns object `id`'s position (`game_object:position()`); `None` for no such object.
  pub fn get_position(&self, id: ObjectId) -> Option<Vec3> {
    self.world.objects.get_records().get(id).map(|record| record.position)
  }

  /// Returns object `id`'s section (`game_object:section()`); `None` for no such object.
  pub fn get_section(&self, id: ObjectId) -> Option<&str> {
    self
      .world
      .objects
      .get_records()
      .get(id)
      .map(|record| record.section.as_str())
  }

  /// Returns object `id`'s server class; `None` for no such object.
  pub(crate) fn get_class(&self, id: ObjectId) -> Option<AlifeClass> {
    self
      .world
      .objects
      .get_records()
      .get(id)
      .map(|record| AlifeClass::from_cls_id(&record.class))
  }
}
