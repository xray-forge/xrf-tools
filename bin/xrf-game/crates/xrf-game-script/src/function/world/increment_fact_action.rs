use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_expression::ExpressionScope;
use xrf_game_facts::FactKind;

use crate::api::game_object_api::GameObjectApi;
use crate::function::action::game_action_error::GameActionError;
use crate::function::game_action::GameAction;
use crate::function::world::add_fact_action::AddFactAction;

/// Adds 1 to an integer fact of the world, such as a count of items brought.
#[derive(Clone, Debug, Definition)]
pub struct IncrementFactAction {
  /// Fact to add 1 to.
  pub fact: DefinitionReference<FactKind>,
}

impl IncrementFactAction {
  fn to_addition(&self) -> AddFactAction {
    AddFactAction {
      fact: self.fact.clone(),
      amount: 1,
    }
  }
}

impl GameAction for IncrementFactAction {
  const NAME: &'static str = "increment_fact";

  type Subject = ();

  fn find_problem(&self, scope: ExpressionScope<'_>) -> Option<String> {
    self.to_addition().find_problem(scope)
  }

  fn run(&self, api: &mut GameObjectApi<'_>, (): ()) -> Result<(), GameActionError> {
    self.to_addition().run(api, ())
  }
}
