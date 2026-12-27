use serde::{Serialize, Serializer};
use xrf_collections::BTreeMap;
use xrf_game_archive::StateKeySpace;
use xrf_game_definition::DefinitionLoader;
use xrf_game_expression::{ExpressionRole, ExpressionScope};
use xrf_game_facts::{FactDefinitions, FactId};

use crate::event::script_event_kind::ScriptEventKind;
use crate::function::expression::game_expression_functions::GameExpressionFunctions;
use crate::logic::rule::declared_rule::DeclaredRule;
use crate::logic::rule::rule_definition::RuleDefinition;
use crate::logic::rule::rule_id::RuleId;
use crate::logic::rule::rule_trigger::RuleTrigger;

/// Rules of a game, in name order, with those each trigger wakes. They are read once at its start and never saved or
/// digested; `RuleStates` keeps what the game knows of them.
#[derive(Debug, Default)]
pub struct RuleDefinitions {
  /// Rules sorted by name. The index of one is its id.
  rules: Vec<DeclaredRule>,
  by_fact: BTreeMap<u32, Vec<RuleId>>,
  by_event: BTreeMap<ScriptEventKind, Vec<RuleId>>,
  intervals: Vec<RuleId>,
}

impl RuleDefinitions {
  /// Reads every rule of `loader`, whose conditions and actions name `facts` and the native functions. Read them after
  /// the facts.
  ///
  /// It is a failure for a rule to wait for nothing or for two things, to do nothing, or to name an entity that what it
  /// waits for does not have.
  pub fn read(loader: &mut DefinitionLoader, facts: &FactDefinitions) -> Self {
    let functions: GameExpressionFunctions<'_> = GameExpressionFunctions::new(facts.get_definition_names());
    let scope: ExpressionScope<'_> = ExpressionScope {
      facts,
      functions: Some(&functions),
      // Each rule is then held to the roles of the event it waits for.
      roles: &ExpressionRole::LIST,
    };
    let mut declared: Self = Self::default();

    for (name, definition) in loader.read_in::<RuleDefinition>(scope) {
      match DeclaredRule::new(name.clone(), definition) {
        Ok(rule) => declared.rules.push(rule),
        Err(problem) => loader.push_definition_failure::<RuleDefinition>(&name, problem),
      }
    }

    declared.index();

    declared
  }

  /// Returns the rule `rule`, or `None` for an id of other definitions.
  pub fn get(&self, rule: RuleId) -> Option<&DeclaredRule> {
    self.rules.get(rule.get_index())
  }

  /// Returns every rule by its id, in name order.
  pub fn iter(&self) -> impl Iterator<Item = (RuleId, &DeclaredRule)> {
    self
      .rules
      .iter()
      .zip(0..)
      .map(|(rule, index)| (RuleId::new(index, &rule.name), rule))
  }

  pub fn len(&self) -> usize {
    self.rules.len()
  }

  pub fn is_empty(&self) -> bool {
    self.rules.is_empty()
  }

  /// Returns the rules that a change of `fact` wakes.
  pub(crate) fn list_by_fact(&self, fact: FactId) -> &[RuleId] {
    self.by_fact.get(&fact.get_number()).map_or(&[], Vec::as_slice)
  }

  /// Returns whether a rule waits for an event, so that a tick without one need not list them.
  pub fn has_events(&self) -> bool {
    !self.by_event.is_empty()
  }

  /// Returns the rules that `event` wakes.
  pub(crate) fn list_by_event(&self, event: ScriptEventKind) -> &[RuleId] {
    self.by_event.get(&event).map_or(&[], Vec::as_slice)
  }

  /// Returns the rules that time wakes.
  pub(crate) fn list_intervals(&self) -> &[RuleId] {
    &self.intervals
  }

  /// Lists the rules by what wakes them.
  fn index(&mut self) {
    let mut by_fact: BTreeMap<u32, Vec<RuleId>> = BTreeMap::new();
    let mut by_event: BTreeMap<ScriptEventKind, Vec<RuleId>> = BTreeMap::new();
    let mut intervals: Vec<RuleId> = Vec::new();

    for (id, rule) in self.iter() {
      match &rule.trigger {
        RuleTrigger::Facts(facts) => {
          for fact in facts {
            by_fact.entry(*fact).or_default().push(id);
          }
        }
        RuleTrigger::Interval(_) => intervals.push(id),
        RuleTrigger::Event(event) => by_event.entry(*event).or_default().push(id),
      }
    }

    self.by_fact = by_fact;
    self.by_event = by_event;
    self.intervals = intervals;
  }
}

impl Serialize for RuleDefinitions {
  /// Writes each rule under its name.
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_map(self.rules.iter().map(|rule| (&rule.name, rule)))
  }
}

impl StateKeySpace for RuleDefinitions {
  fn get_space(&self) -> &'static str {
    RuleId::SPACE
  }

  fn find_key(&self, index: u32) -> Option<&str> {
    self
      .rules
      .get(usize::try_from(index).ok()?)
      .map(|rule| rule.name.as_str())
  }

  fn find_index(&self, key: &str) -> Option<u32> {
    self
      .rules
      .binary_search_by(|rule| rule.name.as_str().cmp(key))
      .ok()
      .and_then(|index| u32::try_from(index).ok())
  }

  fn get_count(&self) -> u32 {
    // Ids are `u32`, so a table never holds more entries.
    u32::try_from(self.len()).unwrap_or(u32::MAX)
  }
}
