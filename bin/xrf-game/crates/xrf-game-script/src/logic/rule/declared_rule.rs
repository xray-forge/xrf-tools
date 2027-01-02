use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};
use xrf_game_expression::Condition;

use crate::event::declaration::event_definitions::EventDefinitions;
use crate::function::action::game_action_call::GameActionCall;
use crate::logic::condition::logic_fields::LogicFields;
use crate::logic::rule::rule_definition::RuleDefinition;
use crate::logic::rule::rule_trigger::RuleTrigger;

/// Rule of a game.
#[derive(Debug)]
pub struct DeclaredRule {
  pub name: String,
  pub trigger: RuleTrigger,
  pub condition: Option<Condition>,
  /// Actions, in the order they run.
  pub actions: Vec<GameActionCall>,
  /// Whether its actions run once in a game.
  pub is_once: bool,
}

impl DeclaredRule {
  /// Creates the rule `name` from its `definition`, whose actions emit `events`.
  ///
  /// # Errors
  ///
  /// Returns the reason it would never run or never do anything.
  pub(crate) fn new(name: String, definition: RuleDefinition, events: &EventDefinitions) -> Result<Self, String> {
    let RuleDefinition {
      on,
      changed,
      every,
      every_game,
      r#if: condition,
      r#do: actions,
      once: is_once,
    } = definition;
    let trigger: RuleTrigger = RuleTrigger::read(on, changed, every, every_game, condition.as_ref())?;

    if actions.is_empty() {
      return Err(String::from("does nothing: write its actions as 'do = set_fact(name)'"));
    }

    if let Some(problem) = LogicFields::find_event_problem(&actions, events) {
      return Err(problem);
    }

    Ok(Self {
      name,
      trigger,
      condition,
      actions,
      is_once,
    })
  }
}

impl Serialize for DeclaredRule {
  /// Writes the text of the condition, from which it was read.
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    let mut rule: S::SerializeStruct = serializer.serialize_struct("DeclaredRule", 4)?;

    rule.serialize_field("trigger", &self.trigger)?;
    rule.serialize_field("condition", &self.condition.as_ref().map(Condition::get_text))?;
    rule.serialize_field("actions", &self.actions)?;
    rule.serialize_field("is_once", &self.is_once)?;
    rule.end()
  }
}
