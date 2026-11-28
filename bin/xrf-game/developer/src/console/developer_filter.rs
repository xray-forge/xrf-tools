use log::Level;

use crate::console::developer_entry::DeveloperEntry;
use crate::console::developer_entry_kind::DeveloperEntryKind;

/// Which of the console's entries show: log records at `level` or above, every kind or the lines entered and their
/// answers alone, and those whose text or target holds `text`, case aside. By default records from info up and every
/// kind show, whatever their text.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeveloperFilter {
  pub level: Level,
  /// Whether only lines entered, their answers and their failures show, the log's records hidden.
  pub is_answers_only: bool,
  pub text: String,
}

impl Default for DeveloperFilter {
  fn default() -> Self {
    Self {
      level: Level::Info,
      is_answers_only: false,
      text: String::new(),
    }
  }
}

impl DeveloperFilter {
  /// The levels the minimum steps through, highest first, then round again: debug shows only where the game itself
  /// logs at debug.
  const LEVELS: [Level; 4] = [Level::Error, Level::Warn, Level::Info, Level::Debug];

  /// Whether `entry` shows; `text` is the filter's text in lower case, made once for every entry weighed.
  pub(crate) fn shows(&self, entry: &DeveloperEntry, text: &str) -> bool {
    let target: &str = match &entry.kind {
      DeveloperEntryKind::Log { level, target } => {
        if self.is_answers_only || *level > self.level {
          return false;
        }

        target
      }
      DeveloperEntryKind::Echo | DeveloperEntryKind::Answer | DeveloperEntryKind::Failure => "",
    };

    text.is_empty() || entry.text.to_lowercase().contains(text) || target.to_lowercase().contains(text)
  }

  /// The lowest level of record worth keeping for the filter: info always, whatever the minimum shown, so raising
  /// the minimum hides records and lowering it again shows them; debug only while the filter shows it.
  pub fn get_kept_level(&self) -> Level {
    self.level.max(Level::Info)
  }

  /// The filter's text in lower case, as `shows` takes it.
  pub(crate) fn get_lower_text(&self) -> String {
    self.text.to_lowercase()
  }

  /// Lowers the minimum level one step, from debug back to errors alone.
  pub(crate) fn step_level(&mut self) {
    let index: usize = Self::LEVELS
      .iter()
      .position(|level| *level == self.level)
      .map_or(0, |index| (index + 1) % Self::LEVELS.len());

    self.level = Self::LEVELS[index];
  }
}
