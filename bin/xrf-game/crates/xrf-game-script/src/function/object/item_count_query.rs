use xrf_game_contract::EntityKind;
use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_objects::{EntityName, ObjectId};

use crate::api::game_query_context::GameQueryContext;
use crate::function::expression::game_function_read::GameFunctionRead;
use crate::function::game_value_query::GameValueQuery;
use crate::logic::wake::world_read::WorldRead;

/// Number of items of one entity that an object carries, those in its bags included. An ammo box counts as one,
/// whatever its rounds.
#[derive(Clone, Debug, Definition)]
pub struct ItemCountQuery {
  /// Entity of the items to count.
  pub item: DefinitionReference<EntityKind>,
}

impl GameValueQuery for ItemCountQuery {
  const NAME: &'static str = "item_count";

  type Subject = ObjectId;

  type Value = u32;

  const IS_OPTIONAL: bool = false;

  fn get_read(&self) -> GameFunctionRead {
    GameFunctionRead::Tracked(WorldRead::Items(EntityName::new(self.item.get_name())))
  }

  fn find(&self, context: &GameQueryContext<'_>, subject: ObjectId) -> Option<u32> {
    context.objects.get_records().get(subject)?;

    let entity: EntityName = EntityName::new(self.item.get_name());
    let count: usize = context
      .objects
      .iter_carried(subject)
      .filter_map(|item| context.objects.get_records().get(item))
      .filter(|record| record.entity == entity)
      .count();

    u32::try_from(count).ok()
  }
}
