use xrf_collections::BTreeSet;
use xrf_game_definition::DefinitionId;
use xrf_game_facts::FactId;
use xrf_game_serialization::{StateKeyChanges, StateSerialize};

use crate::logic::rule::rule_definitions::RuleDefinitions;
use crate::logic::rule::rule_id::RuleId;
use crate::logic::state::rule_state::RuleState;
use crate::logic::wake::world_read::WorldRead;

/// Rules a game has met, with those that have run, and those whose condition holds. Saves and digests keep
/// them, so a load runs nothing again, and a rule added to the tree since the save counts as new.
#[derive(Clone, Debug, Default, Eq, PartialEq, StateSerialize)]
pub struct RuleStates {
  /// One row a rule, sorted by rule.
  rows: Vec<RuleState>,
  /// Rules that a load found changed, to be evaluated on the next tick.
  redefined: BTreeSet<RuleId>,
}

impl RuleStates {
  /// Returns whether `rule` has run in this game.
  pub fn has_run(&self, rule: RuleId) -> bool {
    self.find_row(rule).is_ok_and(|index| self.rows[index].has_run)
  }

  /// Returns whether the condition that `rule` waits for held when last evaluated.
  pub fn is_holding(&self, rule: RuleId) -> bool {
    self.find_row(rule).is_ok_and(|index| self.rows[index].is_holding)
  }

  /// Notes whether the condition that `rule` waits for holds.
  pub(crate) fn set_holding(&mut self, rule: RuleId, is_holding: bool) {
    if let Ok(index) = self.find_row(rule) {
      self.rows[index].is_holding = is_holding;
    }
  }

  /// Notes that `rule` has run.
  pub(crate) fn note_run(&mut self, rule: RuleId) {
    if let Ok(index) = self.find_row(rule) {
      self.rows[index].has_run = true;
    }
  }

  /// Fits the rules of a save to `definitions`: those that `changes` tells of, or that read one of `facts`, whose
  /// declaration changed, are evaluated on the next tick. Whether each had run or held is kept, so one that was
  /// corrected runs, and one that comes to the same runs no second time.
  pub fn reconcile(&mut self, definitions: &RuleDefinitions, facts: &[FactId], changes: &StateKeyChanges) {
    let redefined: Vec<RuleId> = changes
      .iter(RuleId::SPACE)
      .filter_map(|name| definitions.find(name))
      .chain(
        facts
          .iter()
          .flat_map(|fact| definitions.list_by_read(&WorldRead::Fact(fact.get_number())))
          .copied(),
      )
      .filter(|rule| self.find_row(*rule).is_ok())
      .collect();

    self.redefined.extend(redefined);
  }

  /// Takes the rules that a load found changed.
  pub(crate) fn take_redefined(&mut self) -> BTreeSet<RuleId> {
    std::mem::take(&mut self.redefined)
  }

  /// Adds the rules of `definitions` that the game has not met, and returns them.
  pub(crate) fn meet(&mut self, definitions: &RuleDefinitions) -> Vec<RuleId> {
    // Every row is of a declared rule, as a load drops the others, so equal counts mean the same rules.
    if self.rows.len() == definitions.len() {
      return Vec::new();
    }

    let met: Vec<RuleId> = definitions
      .iter()
      .map(|(rule, _)| rule)
      .filter(|rule| self.find_row(*rule).is_err())
      .collect();

    self.rows.extend(met.iter().map(|rule| RuleState {
      rule: *rule,
      has_run: false,
      is_holding: false,
    }));
    self.rows.sort_unstable_by_key(|row| row.rule);

    met
  }

  /// Returns the index of the row of `rule`, or the index it would take.
  fn find_row(&self, rule: RuleId) -> Result<usize, usize> {
    self.rows.binary_search_by_key(&rule, |row| row.rule)
  }
}
