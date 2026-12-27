use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};
use xrf_game_expression::Condition;

use crate::function::action::game_action_call::GameActionCall;
use crate::logic::condition::logic_roles::LogicRoles;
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
  /// Fingerprint of the definition it is read from (`DefinitionLoader::find_fingerprint`).
  pub(crate) fingerprint: Option<u64>,
}

impl DeclaredRule {
  /// Creates the rule `name` from its `definition`, which has `fingerprint`, holding what it names to `roles`.
  ///
  /// # Errors
  ///
  /// Returns the reason it would never run or never do anything.
  pub(crate) fn new(
    name: String,
    definition: RuleDefinition,
    fingerprint: Option<u64>,
    roles: &LogicRoles<'_>,
  ) -> Result<Self, String> {
    let RuleDefinition {
      when,
      r#if: condition,
      r#do: actions,
      once: is_once,
    } = definition;
    let trigger: RuleTrigger = RuleTrigger::read(when, condition.as_ref())?;

    if actions.is_empty() {
      return Err(String::from("does nothing: write its first action as 'do.1'"));
    }

    if let Some(problem) = roles.find_problem(condition.as_ref(), &actions, trigger.get_event()) {
      return Err(problem);
    }

    Ok(Self {
      name,
      trigger,
      condition,
      actions,
      is_once,
      fingerprint,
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
