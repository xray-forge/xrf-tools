use xrf_game_contract::ItemKind;
use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_objects::ObjectId;

use crate::api::game_query_context::GameQueryContext;
use crate::function::expression::game_function_read::GameFunctionRead;
use crate::function::game_value_query::GameValueQuery;
use crate::logic::wake::world_read::WorldRead;

/// Number of items of one definition that an object holds. An ammo box counts as one, whatever its rounds.
#[derive(Clone, Debug, Definition)]
pub struct ItemCountQuery {
  /// Item to count.
  pub item: DefinitionReference<ItemKind>,
}

impl GameValueQuery for ItemCountQuery {
  const NAME: &'static str = "item_count";

  type Subject = ObjectId;

  type Value = u32;

  fn get_read(&self) -> GameFunctionRead {
    GameFunctionRead::Tracked(WorldRead::of_items(self.item.get_name()))
  }

  fn find(&self, context: &GameQueryContext<'_>, subject: ObjectId) -> Option<u32> {
    context.objects.get_records().get(subject)?;

    let count: usize = context
      .objects
      .get_children(subject)
      .iter()
      .filter_map(|item| context.objects.get_records().get(*item))
      // A definition is named in lowercase after its item's section, which X-Ray may write otherwise.
      .filter(|record| record.section.eq_ignore_ascii_case(self.item.get_name()))
      .count();

    u32::try_from(count).ok()
  }
}
