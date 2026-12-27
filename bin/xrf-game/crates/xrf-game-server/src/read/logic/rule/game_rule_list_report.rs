use crate::read::logic::rule::game_rule_list_row::GameRuleListRow;

/// Rules asked for, by name, with the number not listed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct GameRuleListReport {
  pub(crate) rows: Vec<GameRuleListRow>,
  pub(crate) more: usize,
  /// Number of rules the game has.
  pub(crate) declared: usize,
}

impl GameRuleListReport {
  /// Describes one rule per line, then the number not listed.
  pub(crate) fn describe(&self) -> Vec<String> {
    if self.rows.is_empty() {
      return vec![format!("None of the {} declared rules", self.declared)];
    }

    let names: usize = self.rows.iter().map(|row| row.name.len()).max().unwrap_or_default();
    let mut lines: Vec<String> = self
      .rows
      .iter()
      .map(|row| format!("{:names$}  {}", row.name, row.describe()))
      .collect();

    if self.more > 0 {
      lines.push(format!("{} more rules", self.more));
    }

    lines
  }
}
