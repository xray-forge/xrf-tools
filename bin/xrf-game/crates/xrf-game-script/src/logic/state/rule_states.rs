use xrf_game_archive::Archived;

use crate::logic::rule::rule_definitions::RuleDefinitions;
use crate::logic::rule::rule_id::RuleId;
use crate::logic::state::rule_state::RuleState;

/// Rules a game has met, with those that run once and have, and those whose condition holds. Saves and digests keep
/// them, so a load runs nothing again, and a rule added to the tree since the save counts as new.
#[derive(Clone, Debug, Default, Eq, PartialEq, Archived)]
pub struct RuleStates {
  /// One row a rule, sorted by rule.
  rows: Vec<RuleState>,
}

impl RuleStates {
  /// Returns whether `rule` runs once and has run.
  pub fn is_spent(&self, rule: RuleId) -> bool {
    self.find_row(rule).is_ok_and(|index| self.rows[index].is_spent)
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

  /// Notes that `rule`, which runs once, has run.
  pub(crate) fn spend(&mut self, rule: RuleId) {
    if let Ok(index) = self.find_row(rule) {
      self.rows[index].is_spent = true;
    }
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
      is_spent: false,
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
