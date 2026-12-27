use std::time::Duration;

use xrf_game_archive::StateKeySpace;
use xrf_game_expression::{ExpressionRole, ExpressionRoles};
use xrf_game_facts::FactDefinitions;
use xrf_game_objects::ObjectId;
use xrf_game_script::{ConditionReads, DeclaredTransition, LogicCause, RuleTrigger, TransitionTrigger};
use xrf_game_state::GameState;

/// Texts by which tools name what wakes a rule or a transition.
pub(crate) struct GameLogicText;

impl GameLogicText {
  /// Describes `trigger` of a rule, whose facts `facts` declares: `when opened or robbed changes`.
  pub(crate) fn describe_trigger(trigger: &RuleTrigger, facts: &FactDefinitions) -> String {
    match trigger {
      RuleTrigger::Reads(reads) => Self::describe_reads(reads, facts),
      RuleTrigger::Interval(interval) => Self::describe_interval(*interval),
      RuleTrigger::Event(event) => format!("at each {}", event.get_name()),
    }
  }

  /// Describes what `transition` waits for: `at once`, `after 5 s`, `at each death`. `None` for a change of what its
  /// condition reads, which the condition itself names.
  pub(crate) fn describe_wait(transition: &DeclaredTransition) -> Option<String> {
    match transition.trigger {
      TransitionTrigger::Condition => transition
        .condition
        .as_ref()
        .is_none_or(|condition| ConditionReads::of(condition).is_empty())
        .then(|| String::from("at once")),
      TransitionTrigger::After(time) => Some(format!("after {} s", Self::round_seconds(time))),
      TransitionTrigger::Interval(time) => Some(Self::describe_interval(time)),
      TransitionTrigger::Event(event) => Some(format!("at each {}", event.get_name())),
    }
  }

  /// Describes `cause` of a firing in `state`: `robbed changed`.
  pub(crate) fn describe_cause(cause: LogicCause, state: &GameState) -> String {
    match cause {
      LogicCause::Start => String::from("new to the game"),
      LogicCause::Request => String::from("asked for"),
      LogicCause::Entered => String::from("at once"),
      LogicCause::Fact(fact) => match state.static_data.facts.get(fact) {
        Some(declared) => format!("{} changed", declared.name),
        None => String::from("a fact changed"),
      },
      LogicCause::StateMachine(state_machine) => match state.static_data.state_machines.get(state_machine) {
        Some(declared) => format!("{} entered a state", declared.name),
        None => String::from("a state machine entered a state"),
      },
      LogicCause::Items(holder) => format!("the items of {} changed", Self::describe_object(holder, state)),
      LogicCause::Volume(volume) => {
        format!("somebody entered or exited {}", Self::describe_object(volume, state))
      }
      LogicCause::After | LogicCause::Interval => String::from("its time came"),
      LogicCause::Event(event) => String::from(event.get_name()),
    }
  }

  /// Describes an object as `find` lists it: `7327 zat_guide`. Its id alone once it is gone from the game.
  fn describe_object(id: ObjectId, state: &GameState) -> String {
    match state.world.objects.get_records().get(id) {
      Some(record) => format!("{id} {}", record.name),
      None => id.to_string(),
    }
  }

  /// Describes the entities an event concerns, to follow its cause: ` of 7327 zat_guide, killer 7311 zat_bandit`. Empty
  /// without any.
  pub(crate) fn describe_roles(roles: &ExpressionRoles, state: &GameState) -> String {
    roles
      .iter()
      .map(|(role, entity)| match role {
        ExpressionRole::Subject => format!(" of {}", Self::describe_object(entity, state)),
        ExpressionRole::Killer | ExpressionRole::Attacker | ExpressionRole::Item | ExpressionRole::Volume => {
          format!(", {} {}", role.get_name(), Self::describe_object(entity, state))
        }
      })
      .collect()
  }

  /// Describes a change of `reads`: `when opened or robbed changes`.
  fn describe_reads(reads: &ConditionReads, facts: &FactDefinitions) -> String {
    let names: Vec<String> = reads
      .facts
      .iter()
      .filter_map(|fact| facts.find_key(*fact))
      .map(String::from)
      .chain(reads.state_machines.iter().cloned())
      .chain(reads.items.iter().map(|item| format!("who holds {item}")))
      .chain(reads.volumes.iter().map(|volume| format!("who is in {volume}")))
      .collect();

    format!("when {} changes", names.join(" or "))
  }

  fn describe_interval(interval: Duration) -> String {
    format!("every {} s", Self::round_seconds(interval))
  }

  /// Returns `interval` in seconds to the millisecond, without the rest an `f32` adds.
  fn round_seconds(interval: Duration) -> f64 {
    (interval.as_secs_f64() * 1_000.0).round() / 1_000.0
  }
}
