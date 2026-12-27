use xrf_game_objects::{ObjectId, ObjectPlace};
use xrf_math::glam::Vec3;
use xrf_spawn::{AlifeClass, ClsId};

use crate::api::game_object_api::GameObjectApi;

impl GameObjectApi<'_> {
  /// Creates an item of `section` at `position` on the subject's level and graph vertices (`alife():create`).
  ///
  /// The id and record exist at once; the item rows follow and the item comes online when the yield ends. Returns
  /// `None` for a section that makes no item, or when the registry is out of ids.
  pub fn create(&mut self, section: &str, position: Vec3) -> Option<ObjectId> {
    let class: &ClsId = self.context.items.get_class(section)?;
    let standing: Option<ObjectPlace> = self.context.objects.get_place(self.get_subject());
    let id: ObjectId = self.context.objects.create_in_play(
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

  /// Returns the position of object `id` (`game_object:position()`); `None` when it does not exist.
  pub fn get_position(&self, id: ObjectId) -> Option<Vec3> {
    self.context.objects.get_records().get(id).map(|record| record.position)
  }

  /// Returns the section of object `id` (`game_object:section()`); `None` when it does not exist.
  pub fn get_section(&self, id: ObjectId) -> Option<&str> {
    self
      .context
      .objects
      .get_records()
      .get(id)
      .map(|record| record.section.as_str())
  }

  /// Returns the server class of object `id`; `None` when it does not exist.
  pub(crate) fn get_class(&self, id: ObjectId) -> Option<AlifeClass> {
    self
      .context
      .objects
      .get_records()
      .get(id)
      .map(|record| AlifeClass::from_cls_id(&record.class))
  }
}
