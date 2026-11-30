use std::collections::HashMap;

use log::Level;
use xrf_logging::{LogPanic, LogRecord};

use crate::bridge::log::game_error_group::GameErrorGroup;
use crate::bridge::log::game_error_key::GameErrorKey;

/// The warnings and errors of a log, as `game_errors` answers them: each panic whole, then the rest grouped by level,
/// target and identical message with a count, errors first, each level's groups in the order they first came. It holds
/// a bounded number of groups and panics whatever the log holds, counting the rest.
#[derive(Default)]
pub(crate) struct GameErrors {
  /// The groups, in the order they first came.
  groups: Vec<GameErrorGroup>,
  /// Where each group lies in `groups`.
  index: HashMap<GameErrorKey, usize>,
  /// The panics kept whole.
  panics: Vec<LogRecord>,
  /// Panics past [`Self::MOST_PANICS`], counted.
  panics_left: usize,
  /// Records of groups past [`Self::MOST_TRACKED`], counted.
  untracked: usize,
  /// Error records seen.
  errors: usize,
  /// Warning records seen.
  warnings: usize,
}

impl GameErrors {
  /// How many groups are counted: past them, a log is flooded by messages that differ in a number, which a count
  /// serves as well as a list.
  pub(crate) const MOST_TRACKED: usize = 4_096;

  /// How many groups an answer shows: errors first, the rest counted.
  pub(crate) const MOST_SHOWN: usize = 40;

  /// How many panics are kept whole: the first says what went wrong, a second one rarely more.
  pub(crate) const MOST_PANICS: usize = 3;

  /// Counts `record` where it is a warning or an error, keeping a panic whole.
  pub(crate) fn keep(&mut self, record: LogRecord) {
    match record.get_level() {
      Level::Error => self.errors += 1,
      Level::Warn => self.warnings += 1,
      _ => return,
    }

    if record.get_text().starts_with(LogPanic::PREFIX) {
      match self.panics.len() < Self::MOST_PANICS {
        true => self.panics.push(record),
        false => self.panics_left += 1,
      }

      return;
    }

    let key: GameErrorKey = GameErrorKey {
      level: record.get_level(),
      target: record.get_target().to_owned(),
      text: record.get_text().to_owned(),
    };

    if let Some(index) = self.index.get(&key) {
      self.groups[*index].count(&record);
    } else if self.groups.len() < Self::MOST_TRACKED {
      self.index.insert(key, self.groups.len());
      self.groups.push(GameErrorGroup::of(&record));
    } else {
      self.untracked += 1;
    }
  }

  /// The answer: the counts, each panic whole, then at most [`Self::MOST_SHOWN`] groups, errors first, and what was
  /// left out.
  pub(crate) fn describe(&self) -> String {
    if self.errors + self.warnings == 0 {
      return String::from("No error or warning");
    }

    let mut lines: Vec<String> = vec![format!(
      "{} errors and {} warnings: {} panics, {} groups",
      self.errors,
      self.warnings,
      self.panics.len() + self.panics_left,
      self.groups.len()
    )];

    for panic in &self.panics {
      lines.push(format!("Panic:\n{panic}"));
    }

    if self.panics_left > 0 {
      lines.push(format!("{} more panics left out", self.panics_left));
    }

    let ordered: Vec<&GameErrorGroup> = [Level::Error, Level::Warn]
      .into_iter()
      .flat_map(|level| self.groups.iter().filter(move |group| group.level == level))
      .collect();
    let shown: &[&GameErrorGroup] = &ordered[..ordered.len().min(Self::MOST_SHOWN)];
    let left: &[&GameErrorGroup] = &ordered[shown.len()..];

    lines.extend(shown.iter().map(|group| group.describe()));

    if !left.is_empty() {
      lines.push(format!(
        "{} more groups left out, {} records",
        left.len(),
        left.iter().map(|group| group.count).sum::<usize>()
      ));
    }

    if self.untracked > 0 {
      lines.push(format!(
        "{} more records of further messages, past {} groups, not grouped",
        self.untracked,
        Self::MOST_TRACKED
      ));
    }

    lines.join("\n")
  }
}
