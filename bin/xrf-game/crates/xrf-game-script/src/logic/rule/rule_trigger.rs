use serde::{Serialize, Serializer};
use xrf_collections::BTreeSet;
use xrf_game_definition::DefinitionReference;
use xrf_game_expression::Condition;
use xrf_game_facts::FactKind;

use crate::event::declaration::event_kind::EventKind;
use crate::logic::condition::condition_reads::ConditionReads;
use crate::logic::wake::logic_clock::LogicClock;
use crate::logic::wake::logic_period::LogicPeriod;
use crate::logic::wake::world_read::WorldRead;

/// Trigger that wakes a rule.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RuleTrigger {
  /// A change of what its condition reads, or the game first having the rule.
  Reads(BTreeSet<WorldRead>),
  /// A change of one of these facts.
  Changed(Vec<DefinitionReference<FactKind>>),
  /// Each end of this much time, counted from the start of the game.
  Interval(LogicPeriod),
  /// An event, whose fields the rule reads.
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
    every_game: Option<f32>,
    condition: Option<&Condition>,
  ) -> Result<Self, String> {
    let wait = |clock: LogicClock, seconds: f32| LogicPeriod::read(clock, seconds).map(Self::Interval);
    let given: [Option<Result<Self, String>>; 4] = [
      event.map(|event| Ok(Self::Event(event))),
      (!changed.is_empty()).then_some(Ok(Self::Changed(changed))),
      every.map(|seconds| wait(LogicClock::Play, seconds)),
      every_game.map(|seconds| wait(LogicClock::Game, seconds)),
    ];
    let mut given = given.into_iter().flatten();

    match (given.next(), given.next()) {
      (None, _) => Self::read_condition(condition),
      (Some(trigger), None) => trigger,
      _ => Err(String::from(
        "waits for more than one thing: write one of 'on', 'changed', 'every' and 'every_game'",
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
         'changed' with the facts to wait for, 'on', 'every' or 'every_game'"
      ));
    }

    if reads.tracked.is_empty() {
      return Err(String::from(
        "never runs, as its 'if' reads nothing that changes: write 'on', 'changed', 'every' or \
         'every_game'",
      ));
    }

    Ok(Self::Reads(reads.tracked))
  }
}

impl Serialize for RuleTrigger {
  /// Writes what is read as `reads` alone: it is in the rule's condition, and the numbers of facts move with every one
  /// declared.
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    const NAME: &str = "RuleTrigger";

    match self {
      Self::Reads(_) => serializer.serialize_unit_variant(NAME, 0, "reads"),
      Self::Interval(period) => serializer.serialize_newtype_variant(NAME, 1, "interval", period),
      Self::Event(event) => serializer.serialize_newtype_variant(NAME, 2, "event", event),
      Self::Changed(facts) => serializer.serialize_newtype_variant(NAME, 3, "changed", facts),
    }
  }
}
