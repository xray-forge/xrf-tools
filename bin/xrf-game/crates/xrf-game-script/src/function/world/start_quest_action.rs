use std::sync::Arc;

use xrf_game_definition::{Definition, DefinitionNamedValues, DefinitionReference};
use xrf_game_expression::{ExpressionFieldEntry, ExpressionFieldValue, ExpressionParameter, ExpressionType};

use crate::api::game_object_api::GameObjectApi;
use crate::function::action::game_action_error::GameActionError;
use crate::function::action::game_action_requirement::GameActionRequirement;
use crate::function::game_action::GameAction;
use crate::function::world::declared_value::DeclaredValue;
use crate::logic::quest::quest_template::QuestTemplate;
use crate::logic::quest::written::quest_kind::QuestKind;
use crate::logic::state_machine::run::state_machine_error::StateMachineError;

/// Starts a quest that has parameters, by the first of its `starts` whose condition holds now. Its actions run on the
/// next tick. Many of one quest may run at once, each with its own values. It is refused when no start holds, when a
/// value does not fit, and when 1024 run already.
#[derive(Clone, Debug, Definition)]
pub struct StartQuestAction {
  /// Quest to start.
  pub quest: DefinitionReference<QuestKind>,
  /// Values of its parameters, by name: `giver = event.subject, item = medkit, price = 500`. One declared with a `?`
  /// may be left out. A value may be read from a fact, from the event that the action waited for or from a parameter.
  pub values: DefinitionNamedValues<DeclaredValue>,
}

impl StartQuestAction {
  /// Returns what it gives the parameter that `text` reads, as `param.item`, or `None` for what is read as it runs.
  pub fn find_written(&self, text: &str) -> Option<String> {
    self
      .values
      .0
      .get(ExpressionParameter::find_name(text)?)
      .filter(|value| value.read.is_none())
      .map(|value| value.text.clone())
  }
}

impl GameAction for StartQuestAction {
  const NAME: &'static str = "start_quest";

  type Subject = ();

  fn get_requirement(&self) -> Option<GameActionRequirement> {
    Some(GameActionRequirement::Quest(self.clone()))
  }

  fn run(&self, api: &mut GameObjectApi<'_>, (): ()) -> Result<(), GameActionError> {
    let quest: &str = self.quest.get_name();
    let mut values: Vec<ExpressionFieldEntry> = Vec::with_capacity(self.values.0.len());

    for (name, value) in &self.values.0 {
      // A name that the quest does not have is refused with the rest.
      let (kind, is_optional): (ExpressionType, bool) = api
        .find_quest_template(quest)?
        .parameters
        .iter()
        .find(|parameter| parameter.get_name() == name)
        .map_or((ExpressionType::Text, false), |parameter| {
          (parameter.r#type, parameter.is_optional)
        });
      let refuse = |problem: &str| StateMachineError::QuestValues {
        quest: String::from(quest),
        problem: format!("cannot give '{name}': {problem}"),
      };
      // Definitions are checked as they load.
      if let Some(problem) = Some(value)
        .filter(|value| !value.is_none())
        .and_then(|value| value.find_problem(kind, api.get_command_scope()))
      {
        return Err(refuse(&problem).into());
      }

      let value: Option<ExpressionFieldValue> = api.find_value(kind, value).map_err(|problem| refuse(&problem))?;

      if value.is_none() && !is_optional {
        return Err(refuse(QuestTemplate::NO_VALUE).into());
      }

      values.extend(value.map(|value| ExpressionFieldEntry {
        field: Arc::from(name.as_str()),
        value,
      }));
    }

    api.start_quest(quest, &values.into_iter().collect())?;

    Ok(())
  }
}
