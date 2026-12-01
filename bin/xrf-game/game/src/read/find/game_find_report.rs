use serde::Serialize;

use crate::read::find::game_find_row::GameFindRow;

/// What the find read found: the text it looked for, the actor's graph level, the rows (those on the actor's level
/// nearest the actor first, then the rest in id order) and how many more matched past them. Written to an agent as it
/// is: its fields are what an agent reads.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameFindReport {
  /// What was looked for, as asked.
  pub text: String,
  /// The graph level the actor stands on, null where it stands on none or the registry holds no record of it.
  pub actor_level: Option<u8>,
  /// The objects found, as many as asked at most.
  pub rows: Vec<GameFindRow>,
  /// How many more objects matched past the rows.
  pub more_matched: usize,
}

impl GameFindReport {
  /// The lines the console answers with: a row a line, then how many more matched, or that none did.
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
