use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_expression::{ExpressionScope, ExpressionType};
use xrf_game_facts::{FactDefinitions, FactKind};

use crate::api::game_object_api::GameObjectApi;
use crate::function::action::game_action_error::GameActionError;
use crate::function::game_action::GameAction;

/// Adds to an integer fact of the world, such as a count of items brought. A sum past the range of an integer stays at
/// its end.
#[derive(Clone, Debug, Definition)]
pub struct AddFactAction {
  /// Fact to add to.
  pub fact: DefinitionReference<FactKind>,
  /// Amount to add, below 0 to take away.
  #[field(default = 1)]
  pub amount: i32,
}

impl GameAction for AddFactAction {
  const NAME: &'static str = "add_fact";

  type Subject = ();

  fn find_problem(&self, scope: ExpressionScope<'_>) -> Option<String> {
    let name: &str = self.fact.get_name();

    // An undeclared one is refused by the reference to it.
    scope
      .facts
      .find_fact(name)
      .filter(|fact| fact.r#type != ExpressionType::Integer)
      .map(|_| format!("cannot add to the fact '{name}', which is no integer"))
  }

  fn run(&self, api: &mut GameObjectApi<'_>, (): ()) -> Result<(), GameActionError> {
    let definitions: &FactDefinitions = api.context.fact_definitions;

    api.context.facts.add(definitions, self.fact.get_name(), self.amount)?;

    Ok(())
  }
}
