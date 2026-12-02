use log::Level;

use crate::console::developer_entry::DeveloperEntry;
use crate::console::developer_entry_kind::DeveloperEntryKind;

/// Console entry filter: records at `level` or above, all kinds or only entered lines and answers, and entries whose
/// text or target contains `text`, ignoring case. Defaults to info and up, all kinds, any text.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeveloperFilter {
  pub level: Level,
  /// Whether only entered lines, answers and failures show, hiding log records.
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
  /// Minimum levels cycled through, highest first; debug shows only when the game logs at debug.
  const LEVELS: [Level; 4] = [Level::Error, Level::Warn, Level::Info, Level::Debug];

  /// Returns whether `entry` shows; `text` is the lowercased filter text, computed once per pass.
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

  /// Returns the lowest record level to keep: always info, so raising the minimum hides records and lowering it shows
  /// them again; debug only while shown.
  pub fn get_kept_level(&self) -> Level {
    self.level.max(Level::Info)
  }

  /// Returns the lowercased filter text for `shows`.
  pub(crate) fn get_lower_text(&self) -> String {
    self.text.to_lowercase()
  }

  /// Lowers the minimum level one step, wrapping from debug to error.
  pub(crate) fn step_level(&mut self) {
    let index: usize = Self::LEVELS
      .iter()
      .position(|level| *level == self.level)
      .map_or(0, |index| (index + 1) % Self::LEVELS.len());

    self.level = Self::LEVELS[index];
  }
}
