use serde::{Serialize, Serializer};
use xrf_game_definition::{DefinitionLoader, DefinitionTable};
use xrf_game_expression::{Condition, ExpressionScope};
use xrf_game_facts::FactDefinitions;
use xrf_game_serialization::StateKeySpace;

use crate::event::declaration::event_definitions::EventDefinitions;
use crate::event::declaration::event_id::EventId;
use crate::function::action::game_action_call::GameActionCall;
use crate::function::expression::game_expression_functions::GameExpressionFunctions;
use crate::logic::condition::logic_fields::LogicFields;
use crate::logic::rule::declared_rule::DeclaredRule;
use crate::logic::rule::rule_checks::RuleChecks;
use crate::logic::rule::rule_definition::RuleDefinition;
use crate::logic::rule::rule_id::RuleId;
use crate::logic::rule::rule_trigger::RuleTrigger;
use crate::logic::state_machine::declared::state_machine_definitions::StateMachineDefinitions;
use crate::logic::wake::logic_index::LogicIndex;
use crate::logic::wake::world_read::WorldRead;

/// Rules of a game, in name order, with those each trigger wakes. They are read once at its start and never saved or
/// digested; `RuleStates` keeps what the game knows of them.
#[derive(Debug, Default)]
pub struct RuleDefinitions {
  /// Rules, in name order.
  rules: DefinitionTable<RuleId, DeclaredRule>,
  waiting: LogicIndex<RuleId>,
  intervals: Vec<RuleId>,
}

impl RuleDefinitions {
  /// Reads every rule of `loader`, whose conditions and actions name `facts`, `events`, `state_machines` and the native
  /// functions. Read them after those.
  ///
  /// It is a failure for a rule to wait for nothing or for two things, to do nothing, to read a field that what it
  /// waits for does not have, to ask for a state that a state machine does not have, or to run at what it emits without
  /// end.
  pub fn read(
    loader: &mut DefinitionLoader,
    facts: &FactDefinitions,
    events: &EventDefinitions,
    state_machines: &StateMachineDefinitions,
  ) -> Self {
    let functions: GameExpressionFunctions<'_> = GameExpressionFunctions::new(facts.get_definition_names());
    let scope: ExpressionScope<'_> = ExpressionScope {
      facts,
      functions: Some(&functions),
      events: Some(events),
      fields: &[],
      has_subject: false,
      objects: None,
    };
    let mut declared: Self = Self::default();

    for (name, definition) in loader.read_in::<RuleDefinition>(scope) {
      for problem in state_machines.list_read_problems(definition.r#if.iter()) {
        loader.push_failure::<RuleDefinition>(&name, "if", problem);
      }

      for problem in state_machines.list_start_problems(&definition.r#do) {
        loader.push_definition_failure::<RuleDefinition>(&name, problem);
      }

      match DeclaredRule::new(name.clone(), definition, events) {
        Ok(rule) => {
          for hidden in LogicFields::new(rule.condition.as_ref(), &rule.actions).list_hidden(facts) {
            loader.push_warning::<RuleDefinition>(&name, hidden);
          }

          declared.rules.push(name, rule);
        }
        Err(problem) => loader.push_definition_failure::<RuleDefinition>(&name, problem),
      }
    }

    declared.rules.read_fingerprints::<RuleDefinition>(loader);
    declared.index(facts, events);
    RuleChecks {
      rules: &declared,
      events,
    }
    .check(loader);

    declared
  }

  /// Returns the rule `rule`, or `None` for an id of other definitions.
  pub fn get(&self, rule: RuleId) -> Option<&DeclaredRule> {
    self.rules.get(rule)
  }

  /// Returns every rule by its id, in name order.
  pub fn iter(&self) -> impl Iterator<Item = (RuleId, &DeclaredRule)> {
    self.rules.iter()
  }

  /// Returns the condition of each rule that has one, with the rule's name.
  pub fn list_conditions(&self) -> impl Iterator<Item = (&str, &Condition)> {
    self
      .iter()
      .filter_map(|(_, rule)| Some((rule.name.as_str(), rule.condition.as_ref()?)))
  }

  /// Returns every action of a rule, with the rule's name.
  pub fn list_actions(&self) -> impl Iterator<Item = (&str, &GameActionCall)> {
    self
      .iter()
      .flat_map(|(_, rule)| rule.actions.iter().map(|action| (rule.name.as_str(), action)))
  }

  /// Returns the id of the rule `name`.
  pub fn find(&self, name: &str) -> Option<RuleId> {
    self.rules.find(name)
  }

  /// Returns the declared name closest to the misspelt `name`, if any is close.
  pub fn find_closest(&self, name: &str) -> Option<&str> {
    self.rules.find_closest(name)
  }

  /// Returns the key space by which a save names rules.
  pub fn get_key_space(&self) -> &dyn StateKeySpace {
    &self.rules
  }

  pub fn len(&self) -> usize {
    self.rules.len()
  }

  pub fn is_empty(&self) -> bool {
    self.rules.is_empty()
  }

  /// Returns whether a rule waits for an event, so that a tick without one need not list them.
  pub fn has_events(&self) -> bool {
    self.waiting.has_events()
  }

  /// Returns the rules that a change of `read` wakes.
  pub(crate) fn list_by_read(&self, read: &WorldRead) -> &[RuleId] {
    self.waiting.list_by_read(read)
  }

  /// Returns the rules that `event` wakes.
  pub(crate) fn list_by_event(&self, event: EventId) -> &[RuleId] {
    self.waiting.list_by_event(event)
  }

  /// Returns the rules that time wakes.
  pub(crate) fn list_intervals(&self) -> &[RuleId] {
    &self.intervals
  }

  /// Lists the rules by what wakes them: changes of `facts` and more, `events` and time.
  fn index(&mut self, facts: &FactDefinitions, events: &EventDefinitions) {
    let mut waiting: LogicIndex<RuleId> = LogicIndex::default();
    let mut intervals: Vec<RuleId> = Vec::new();

    for (id, rule) in self.iter() {
      match &rule.trigger {
        RuleTrigger::Reads(reads) => {
          for read in reads {
            waiting.add_read(read.clone(), id);
          }
        }
        RuleTrigger::Changed(named) => {
          for read in WorldRead::list_facts(named, facts) {
            waiting.add_read(read, id);
          }
        }
        RuleTrigger::Interval(_) => intervals.push(id),
        RuleTrigger::Event(event) => {
          if let Some(event) = events.find(event.get_name()) {
            waiting.add_event(event, id);
          }
        }
      }
    }

    self.waiting = waiting;
    self.intervals = intervals;
  }
}

impl Serialize for RuleDefinitions {
  /// Writes each rule under its name.
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    self.rules.serialize(serializer)
  }
}
