use serde::Serialize;

use crate::read::find::game_find_row::GameFindRow;

/// Find read result written to agents as is: search text, actor graph level, rows (actor-level nearest first, then by
/// id) and further matches.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameFindReport {
  /// Search text as asked.
  pub(crate) text: String,
  /// Actor graph level; null without one or without an actor record.
  pub(crate) actor_level: Option<u8>,
  /// Found objects, at most as many as asked.
  pub(crate) rows: Vec<GameFindRow>,
  /// Further matches beyond the rows.
  pub(crate) more_matched: usize,
}

impl GameFindReport {
  /// Describes one row per line, then further matches, or that none matched.
  pub(crate) fn describe(&self) -> Vec<String> {
    if self.rows.is_empty() && self.more_matched == 0 {
      return vec![format!(
        "No object's name, section, class or story id holds '{}', nor is it an object's id",
        self.text
      )];
    }

    let mut lines: Vec<String> = self.rows.iter().map(GameFindRow::describe).collect();

    if self.more_matched > 0 {
      lines.push(format!(
        "{} more matched: ask for more rows, as find {} <count>",
        self.more_matched, self.text
      ));
    }

    lines
  }
}
