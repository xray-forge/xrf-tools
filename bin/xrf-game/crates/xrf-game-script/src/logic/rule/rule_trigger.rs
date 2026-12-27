use std::time::Duration;

use serde::{Serialize, Serializer};
use xrf_game_expression::{Condition, ExpressionRole};

use crate::event::script_event_kind::ScriptEventKind;
use crate::logic::condition::condition_reads::ConditionReads;
use crate::logic::rule::rule_when::RuleWhen;

/// What wakes a rule.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RuleTrigger {
  /// A change of what its condition reads, or the game first having the rule.
  Reads(ConditionReads),
  /// Each end of this much simulated time, counted from the start of the game.
  Interval(Duration),
  /// An event, whose entities the rule runs for.
  Event(ScriptEventKind),
}

impl RuleTrigger {
  /// Returns the trigger that `when` names, or what `condition` reads without one.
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
      None => match condition.map(ConditionReads::of) {
        Some(reads) if !reads.is_empty() => Ok(Self::Reads(reads)),
        _ => Err(String::from(
          "never runs, as its 'if' reads nothing that tells of a change: write 'when.event' or 'when.every'",
        )),
      },
    }
  }

  /// Returns the roles of the entities the rule runs for.
  pub(crate) fn get_roles(&self) -> &'static [ExpressionRole] {
    match self {
      Self::Event(event) => event.get_roles(),
      Self::Reads(_) | Self::Interval(_) => &[],
    }
  }
}

impl Serialize for RuleTrigger {
  /// Writes what is read as `reads` alone: it is in the rule's condition, and the numbers of facts move with every one
  /// declared.
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    const NAME: &str = "RuleTrigger";

    match self {
      Self::Reads(_) => serializer.serialize_unit_variant(NAME, 0, "reads"),
      Self::Interval(interval) => serializer.serialize_newtype_variant(NAME, 1, "interval", &interval.as_secs_f32()),
      Self::Event(event) => serializer.serialize_newtype_variant(NAME, 2, "event", event),
    }
  }
}
