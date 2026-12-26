use log::Level;
use xrf_collections::HashMap;
use xrf_logging::{LogPanic, LogRecord};

use crate::bridge::log::game_error_group::GameErrorGroup;
use crate::bridge::log::game_error_key::GameErrorKey;

/// Warnings and errors of a log as `game_errors` returns them: panics whole, then groups with counts.
///
/// Groups share a level, target and message and are listed errors first, in first-seen order. Panics and groups are
/// bounded, and the rest are counted.
#[derive(Default)]
pub(crate) struct GameErrors {
  /// Groups in first-seen order.
  groups: Vec<GameErrorGroup>,
  /// Index of each group in `groups`.
  index: HashMap<GameErrorKey, usize>,
  /// Panics kept whole.
  panics: Vec<LogRecord>,
  /// Count of panics past [`Self::MOST_PANICS`].
  panics_left: usize,
  /// Count of records in groups past [`Self::MOST_TRACKED`].
  untracked: usize,
  /// Error records seen.
  errors: usize,
  /// Warning records seen.
  warnings: usize,
}

impl GameErrors {
  /// Maximum tracked groups; beyond them, records are only counted, as when each message differs in a number.
  pub(crate) const MOST_TRACKED: usize = 4_096;

  /// Maximum groups shown per answer, errors first; the rest are counted.
  pub(crate) const MOST_SHOWN: usize = 40;

  /// Maximum panics kept whole; the first usually explains the failure.
  pub(crate) const MOST_PANICS: usize = 3;

  /// Counts `record` if it is a warning or error, keeping panics whole.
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

  /// Formats the answer: counts, each panic whole, then up to [`Self::MOST_SHOWN`] groups, errors first, and what was
  /// omitted.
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
