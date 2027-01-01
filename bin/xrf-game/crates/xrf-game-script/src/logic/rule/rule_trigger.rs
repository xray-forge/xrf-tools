use std::time::Duration;

use serde::{Serialize, Serializer};
use xrf_collections::BTreeSet;
use xrf_game_definition::DefinitionReference;
use xrf_game_expression::Condition;
use xrf_game_facts::FactKind;

use crate::event::declaration::event_kind::EventKind;
use crate::logic::condition::condition_reads::ConditionReads;
use crate::logic::wake::world_read::WorldRead;

/// Trigger that wakes a rule.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RuleTrigger {
  /// A change of what its condition reads, or the game first having the rule.
  Reads(BTreeSet<WorldRead>),
  /// A change of one of these facts.
  Changed(Vec<DefinitionReference<FactKind>>),
  /// Each end of this much simulated time, counted from the start of the game.
  Interval(Duration),
  /// An event, whose entities the rule runs for.
  Event(DefinitionReference<EventKind>),
}

impl RuleTrigger {
  /// Returns the one trigger given, or what `condition` reads without any.
  ///
  /// # Errors
  ///
  /// Returns the reason nothing would wake the rule, or more than one thing.
  pub(crate) fn read(
    event: Option<DefinitionReference<EventKind>>,
    changed: Vec<DefinitionReference<FactKind>>,
    every: Option<f32>,
    condition: Option<&Condition>,
  ) -> Result<Self, String> {
    match (changed.is_empty(), event, every) {
      (true, None, None) => Self::read_condition(condition),
      (false, None, None) => Ok(Self::Changed(changed)),
      (true, Some(event), None) => Ok(Self::Event(event)),
      (true, None, Some(seconds)) => Duration::try_from_secs_f32(seconds)
        .map(Self::Interval)
        .map_err(|error| format!("cannot run every {seconds} seconds: {error}")),
      _ => Err(String::from(
        "waits for more than one thing: write one of 'on', 'changed' and 'every'",
      )),
    }
  }

  /// Returns the trigger of a rule that waits for what `condition` reads.
  ///
  /// # Errors
  ///
  /// Returns the reason nothing would wake it, or not all that `condition` reads would.
  fn read_condition(condition: Option<&Condition>) -> Result<Self, String> {
    let reads: ConditionReads = condition.map(ConditionReads::of).unwrap_or_default();

    if let Some(untracked) = reads.describe_untracked() {
      return Err(format!(
        "waits for a change of what its 'if' reads, and nothing tells when {untracked} changes: write \
         'changed' with the facts to wait for, 'on' or 'every'"
      ));
    }

    if reads.tracked.is_empty() {
      return Err(String::from(
        "never runs, as its 'if' reads nothing that changes: write 'on', 'changed' or 'every'",
      ));
    }

    Ok(Self::Reads(reads.tracked))
  }

  /// Returns the event it waits for, if it is one.
  pub(crate) fn get_event(&self) -> Option<&DefinitionReference<EventKind>> {
    match self {
      Self::Event(event) => Some(event),
      _ => None,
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
      Self::Changed(facts) => serializer.serialize_newtype_variant(NAME, 3, "changed", facts),
    }
  }
}
