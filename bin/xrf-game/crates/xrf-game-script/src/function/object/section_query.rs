use xrf_game_definition::Definition;
use xrf_game_objects::ObjectId;

use crate::api::game_object_api::GameObjectApi;
use crate::function::game_value_query::GameValueQuery;

/// Name of the section an object was made from, such as `wpn_ak74`.
#[derive(Clone, Copy, Debug, Definition)]
pub struct SectionQuery {}

impl GameValueQuery for SectionQuery {
  const NAME: &'static str = "section";

  type Subject = ObjectId;

  type Value = String;

  fn find(&self, api: &GameObjectApi<'_>, subject: ObjectId) -> Option<String> {
    api
      .context
      .objects
      .get_records()
      .get(subject)
      .map(|record| record.section.clone())
  }
}
