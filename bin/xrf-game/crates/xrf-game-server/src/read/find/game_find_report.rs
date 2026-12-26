use serde::Serialize;

use crate::read::find::game_find_row::GameFindRow;

/// Result of a find read, returned to agents as is.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameFindReport {
  /// Text searched for.
  pub(crate) text: String,
  /// Graph level of the actor; null when it is on none or has no record.
  pub(crate) actor_level: Option<u8>,
  /// Found objects: those on the actor's level nearest first, then the rest by id.
  pub(crate) rows: Vec<GameFindRow>,
  /// Number of matches not listed.
  pub(crate) more_matched: usize,
}

impl GameFindReport {
  /// Describes one row per line, then the number of further matches.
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
