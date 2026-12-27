use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_facts::FactKind;

use crate::api::game_object_api::GameObjectApi;
use crate::function::game_action::GameAction;

/// Sets a fact of the world, which saves keep. A value the fact does not take changes nothing.
#[derive(Clone, Debug, Definition)]
pub struct SetFactAction {
  /// Fact to set.
  pub fact: DefinitionReference<FactKind>,
  /// New value, as the fact's definition writes its default. A boolean without one becomes true.
  pub value: Option<String>,
}

impl GameAction for SetFactAction {
  const NAME: &'static str = "set_fact";

  type Subject = ();

  fn run(&self, api: &mut GameObjectApi<'_>, (): ()) -> bool {
    let definitions = api.context.fact_definitions;

    api
      .context
      .facts
      .set(definitions, self.fact.get_name(), self.value.as_deref())
      .is_ok()
  }
}
