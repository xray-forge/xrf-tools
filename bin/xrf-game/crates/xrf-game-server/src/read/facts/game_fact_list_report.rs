use crate::read::facts::game_fact_list_row::GameFactListRow;

/// Facts asked for, by name, with the number not listed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct GameFactListReport {
  pub(crate) rows: Vec<GameFactListRow>,
  pub(crate) more: usize,
  /// Number of facts the game has.
  pub(crate) declared: usize,
}

impl GameFactListReport {
  /// Describes one fact per line, then the number not listed.
  pub(crate) fn describe(&self) -> Vec<String> {
    if self.rows.is_empty() {
      return vec![format!("None of the {} declared facts", self.declared)];
    }

    let names: usize = self.rows.iter().map(|row| row.name.len()).max().unwrap_or_default();
    let mut lines: Vec<String> = self
      .rows
      .iter()
      .map(|GameFactListRow { name, value, default }| match default {
        Some(default) => format!("{name:names$}  {value}, by default {default}"),
        None => format!("{name:names$}  {value}"),
      })
      .collect();

    if self.more > 0 {
      lines.push(format!("{} more facts", self.more));
    }

    lines
  }
}
