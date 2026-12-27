use std::time::Duration;

use serde::{Serialize, Serializer};
use xrf_collections::BTreeSet;
use xrf_game_expression::{Condition, ExpressionRole};

use crate::event::script_event_kind::ScriptEventKind;
use crate::logic::rule::rule_when::RuleWhen;

/// What wakes a rule.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RuleTrigger {
  /// A change of one of these facts, by their numbers, or the game first having the rule.
  Facts(BTreeSet<u32>),
  /// Each end of this much simulated time, counted from the start of the game.
  Interval(Duration),
  /// An event, whose entities the rule runs for.
  Event(ScriptEventKind),
}

impl RuleTrigger {
  /// Returns the trigger that `when` names, or the facts `condition` reads without one.
  ///
  /// # Errors
  ///
  /// Returns the reason nothing would wake the rule, or more than one thing.
  pub(crate) fn read(when: Option<RuleWhen>, condition: Option<&Condition>) -> Result<Self, String> {
    match when {
      Some(RuleWhen {
        event: Some(event),
        every: None,
      }) => Ok(Self::Event(event)),
      Some(RuleWhen {
        event: None,
        every: Some(seconds),
      }) => Duration::try_from_secs_f32(seconds)
        .map(Self::Interval)
        .map_err(|error| format!("cannot run every {seconds} seconds: {error}")),
      Some(_) => Err(String::from("waits for two things: write 'when.event' or 'when.every'")),
      None => match condition.map(Condition::list_facts) {
        Some(facts) if !facts.is_empty() => Ok(Self::Facts(facts)),
        _ => Err(String::from(
          "never runs, as its 'if' reads no fact: write 'when.event' or 'when.every'",
        )),
      },
    }
  }

  /// Returns the roles of the entities the rule runs for.
  pub(crate) fn get_roles(&self) -> &'static [ExpressionRole] {
    match self {
      Self::Event(event) => event.get_roles(),
      Self::Facts(_) | Self::Interval(_) => &[],
    }
  }
}

impl Serialize for RuleTrigger {
  /// Writes the facts as `facts` alone: they are those of the rule's condition, and their numbers move with every fact
  /// declared.
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    const NAME: &str = "RuleTrigger";

    match self {
      Self::Facts(_) => serializer.serialize_unit_variant(NAME, 0, "facts"),
      Self::Interval(interval) => serializer.serialize_newtype_variant(NAME, 1, "interval", &interval.as_secs_f32()),
      Self::Event(event) => serializer.serialize_newtype_variant(NAME, 2, "event", event),
    }
  }
}
