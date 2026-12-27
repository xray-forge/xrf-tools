use xrf_game_definition::Definition;
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::api::game_object_api::GameObjectApi;
use crate::function::game_value_query::GameValueQuery;

/// Position of an object in its level, in metres.
#[derive(Clone, Copy, Debug, Definition)]
pub struct PositionQuery {}

impl GameValueQuery for PositionQuery {
  const NAME: &'static str = "position";

  type Subject = ObjectId;

  type Value = Vec3;

  fn find(&self, api: &GameObjectApi<'_>, subject: ObjectId) -> Option<Vec3> {
    api
      .context
      .objects
      .get_records()
      .get(subject)
      .map(|record| record.position)
  }
}
