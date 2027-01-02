use std::time::Duration;

use xrf_collections::{BTreeMap, BTreeSet};
use xrf_game_definition::DefinitionReference;
use xrf_game_expression::{
  ExpressionField, ExpressionFieldEntry, ExpressionFieldValue, ExpressionFields, ExpressionParameter,
};
use xrf_game_facts::{FactDefinitions, FactKind};
use xrf_game_inventory::{LoadoutChoice, Loadouts, SupplyItem, SupplyList};
use xrf_game_objects::ObjectId;
use xrf_game_script::{
  ConditionReads, DeclaredTransition, LogicCause, LogicClock, LogicPeriod, QuestReward, RuleTrigger, TransitionTrigger,
  WorldChange, WorldRead,
};
use xrf_game_state::GameState;

/// Texts by which tools name what wakes a rule or a transition.
pub(crate) struct GameLogicText;

impl GameLogicText {
  /// Describes `trigger` of a rule, whose facts `facts` declares: `when opened or robbed changes`.
  pub(crate) fn describe_trigger(trigger: &RuleTrigger, facts: &FactDefinitions) -> String {
    match trigger {
      RuleTrigger::Reads(reads) => Self::describe_reads(reads, facts),
      RuleTrigger::Changed(named) => Self::describe_changed(named),
      RuleTrigger::Interval(interval) => format!("every {}", Self::describe_period(interval, None)),
      RuleTrigger::Event(event) => format!("at each {}", event.get_name()),
    }
  }

  /// Describes what `transition` waits for: `at once`, `after 5 s`, `at each death`. `None` for a change of what its
  /// condition reads, which the condition itself names. A `time` stands in place of the seconds that are not known yet.
  pub(crate) fn describe_wait(transition: &DeclaredTransition, time: Option<&str>) -> Option<String> {
    let describe = |period: &LogicPeriod| Self::describe_period(period, time);

    match &transition.trigger {
      TransitionTrigger::Condition => transition
        .condition
        .as_ref()
        .is_none_or(|condition| ConditionReads::of(condition).tracked.is_empty())
        .then(|| String::from("at once")),
      TransitionTrigger::Changed(named) => Some(Self::describe_changed(named)),
      TransitionTrigger::After(period) => Some(format!("after {}", describe(period))),
      TransitionTrigger::Deadline(period) => Some(format!("{} after its start", describe(period))),
      TransitionTrigger::Interval(period) => Some(format!("every {}", describe(period))),
      TransitionTrigger::Event(event) => Some(format!("at each {}", event.get_name())),
      TransitionTrigger::Objectives => Some(String::from("once every objective is done")),
    }
  }

  /// Lists `rewards` of a quest, each loadout with what `loadouts` holds of it.
  pub(crate) fn list_rewards(rewards: &[QuestReward], loadouts: &Loadouts) -> Vec<String> {
    rewards
      .iter()
      .map(|reward| match reward {
        QuestReward::Loadout(name) => match loadouts.resolve(&LoadoutChoice::Named(name.clone())) {
          Some(list) => format!("{reward} ({})", Self::describe_supplies(&list)),
          None => reward.to_string(),
        },
        QuestReward::Money(_) | QuestReward::Item { .. } => reward.to_string(),
      })
      .collect()
  }

  /// Describes the money and the items of `list`: `500 money, 2 medkit, 3 bread at 50% each`.
  fn describe_supplies(list: &SupplyList) -> String {
    let money: Option<String> = (list.money > 0).then(|| format!("{} money", list.money));
    let items = list.items.iter().map(|item| {
      let SupplyItem {
        entity,
        count,
        probability,
      } = item;

      if *probability < 1.0 {
        // Rounded to a tenth of a percent, as 0.3 times 100 is a little more than 30.
        format!("{count} {entity} at {}% each", (probability * 1000.0).round() / 10.0)
      } else {
        format!("{count} {entity}")
      }
    });

    let supplies: Vec<String> = money.into_iter().chain(items).collect();

    if supplies.is_empty() {
      String::from("nothing")
    } else {
      supplies.join(", ")
    }
  }

  /// Describes `cause` of a firing in `state`: `robbed changed`.
  pub(crate) fn describe_cause(cause: &LogicCause, state: &GameState) -> String {
    match cause {
      LogicCause::Start => String::from("new to the game"),
      LogicCause::Redefined => String::from("its definition changed"),
      LogicCause::Request => String::from("asked for"),
      LogicCause::Entered => String::from("at once"),
      LogicCause::Changed(change) => Self::describe_change(change, state),
      LogicCause::Objectives => String::from("every objective is done"),
      LogicCause::After | LogicCause::Interval => String::from("its time came"),
      LogicCause::Event(event) => match state.static_data.events.get(*event) {
        Some(event) => event.name.clone(),
        None => String::from("an event"),
      },
    }
  }

  /// Describes `change`: `robbed changed`, `7327 zat_guide died or came to life`.
  fn describe_change(change: &WorldChange, state: &GameState) -> String {
    let object: String = change
      .object
      .map_or_else(|| String::from("somebody"), |id| Self::describe_object(id, state));

    match &change.read {
      WorldRead::Fact(fact) => match state.static_data.facts.find_by_number(*fact) {
        Some(fact) => format!("{} changed", fact.name),
        None => String::from("a fact changed"),
      },
      WorldRead::StateMachine(name) if change.object.is_some() => {
        format!("{name} of {object} entered a state or ended")
      }
      WorldRead::StateMachine(name) => format!("{name} entered a state"),
      WorldRead::Items(item) => format!("the {item} items of {object} changed"),
      WorldRead::Volume(name) => format!("{object} entered or exited {name}"),
      WorldRead::Money => format!("the money of {object} changed"),
      WorldRead::Life => format!("{object} died or came to life"),
    }
  }

  /// Describes an object as `find` lists it: `7327 zat_guide`. Its id alone once it is gone from the game.
  pub(crate) fn describe_object(id: ObjectId, state: &GameState) -> String {
    match state.world.objects.get_records().get(id) {
      Some(record) => format!("{id} {}", record.name),
      None => id.to_string(),
    }
  }

  /// Describes the subject of a state machine, to follow its name: ` of 7327 zat_guide`. Empty for one without it.
  pub(crate) fn describe_subject(subject: Option<ObjectId>, state: &GameState) -> String {
    subject
      .map(|subject| format!(" of {}", Self::describe_object(subject, state)))
      .unwrap_or_default()
  }

  /// Returns what a quest was started with by the names of its parameters: `giver`, `7327 zat_guide`.
  pub(crate) fn list_values(values: &ExpressionFields, state: &GameState) -> BTreeMap<String, String> {
    values
      .iter()
      .map(|ExpressionFieldEntry { field, value }| {
        let value: String = match value {
          ExpressionFieldValue::Object(object) => Self::describe_object(*object, state),
          value => value.to_string(),
        };

        (
          String::from(ExpressionParameter::find_name(field).unwrap_or(field)),
          value,
        )
      })
      .collect()
  }

  /// Describes what an event tells, to follow its cause: ` of 7327 zat_guide, killer 7311 zat_bandit, amount 0.5`.
  /// Empty for one that tells nothing.
  pub(crate) fn describe_fields(fields: &ExpressionFields, state: &GameState) -> String {
    fields
      .iter()
      .map(|ExpressionFieldEntry { field, value }| match (&**field, value) {
        (ExpressionField::SUBJECT, ExpressionFieldValue::Object(object)) => {
          format!(" of {}", Self::describe_object(*object, state))
        }
        (name, ExpressionFieldValue::Object(object)) => format!(", {name} {}", Self::describe_object(*object, state)),
        (name, value) => format!(", {name} {value}"),
      })
      .collect()
  }

  /// Describes a change of `reads`: `when opened or robbed changes`.
  fn describe_reads(reads: &BTreeSet<WorldRead>, facts: &FactDefinitions) -> String {
    let names: Vec<String> = reads
      .iter()
      .filter_map(|read| match read {
        WorldRead::Fact(fact) => facts.find_by_number(*fact).map(|fact| fact.name.clone()),
        WorldRead::StateMachine(name) => Some(name.to_string()),
        WorldRead::Items(item) => Some(format!("who holds {item}")),
        WorldRead::Volume(volume) => Some(format!("who is in {volume}")),
        WorldRead::Money => Some(String::from("who has how much money")),
        WorldRead::Life => Some(String::from("who is alive")),
      })
      .collect();

    format!("when {} changes", names.join(" or "))
  }

  /// Describes a wait for the facts `named` alone: `at each change of brought`.
  fn describe_changed(named: &[DefinitionReference<FactKind>]) -> String {
    let names: Vec<&str> = named.iter().map(DefinitionReference::get_name).collect();

    format!("at each change of {}", names.join(" or "))
  }

  /// Describes `period`: `5 s`, `7200 s of game time`, with `time` in place of its seconds if given.
  fn describe_period(period: &LogicPeriod, time: Option<&str>) -> String {
    let clock: &str = match period.clock {
      LogicClock::Play => "",
      LogicClock::Game => " of game time",
    };

    match time {
      Some(time) => format!("{time} s{clock}"),
      None => format!("{} s{clock}", Self::round_seconds(period.length)),
    }
  }

  /// Returns `interval` in seconds to the millisecond, without the rest an `f32` adds.
  fn round_seconds(interval: Duration) -> f64 {
    (interval.as_secs_f64() * 1_000.0).round() / 1_000.0
  }
}
