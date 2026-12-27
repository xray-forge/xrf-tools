use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};
use xrf_collections::BTreeSet;
use xrf_game_expression::{Condition, ExpressionRole};

use crate::event::script_event_kind::ScriptEventKind;
use crate::function::action::game_action_call::GameActionCall;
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
  /// Creates the rule `name` from its `definition`.
  ///
  /// # Errors
  ///
  /// Returns the reason it would never run or never do anything.
  pub(crate) fn new(name: String, definition: RuleDefinition) -> Result<Self, String> {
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

    let named: BTreeSet<ExpressionRole> = condition
      .iter()
      .flat_map(Condition::list_roles)
      .chain(actions.iter().filter_map(GameActionCall::get_role))
      .collect();

    if let Some(role) = named.into_iter().find(|role| !trigger.get_roles().contains(role)) {
      return Err(format!(
        "names '{}', which only a rule that waits for {} has",
        role.get_name(),
        Self::describe_events(role)
      ));
    }

    Ok(Self {
      name,
      trigger,
      condition,
      actions,
      is_once,
    })
  }

  /// Returns the events that have an entity of `role`, quoted: `'hit' or 'death'`.
  fn describe_events(role: ExpressionRole) -> String {
    ScriptEventKind::LIST
      .into_iter()
      .filter(|event| event.get_roles().contains(&role))
      .map(|event| format!("'{}'", event.get_name()))
      .collect::<Vec<String>>()
      .join(" or ")
  }
}

impl Serialize for DeclaredRule {
  /// Writes the texts of the condition and the actions, from which both were read.
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    let actions: Vec<&str> = self.actions.iter().map(GameActionCall::get_text).collect();
    let mut rule: S::SerializeStruct = serializer.serialize_struct("DeclaredRule", 4)?;

    rule.serialize_field("trigger", &self.trigger)?;
    rule.serialize_field("condition", &self.condition.as_ref().map(Condition::get_text))?;
    rule.serialize_field("actions", &actions)?;
    rule.serialize_field("is_once", &self.is_once)?;
    rule.end()
  }
}
