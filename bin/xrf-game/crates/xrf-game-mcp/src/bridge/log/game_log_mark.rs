use std::fmt;
use std::path::Path;

use crate::bridge::log::game_logs::GameLogs;

/// Position where an earlier log read stopped: the log file name and the offset after the last whole line. Agents pass
/// it back as `after` to read only newer records; written `<file>@<offset>` and kept as given.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct GameLogMark {
  /// Bare log file name.
  pub(crate) file: String,
  /// Byte offset after the last whole line read.
  pub(crate) offset: u64,
}

impl GameLogMark {
  /// Maximum mark length, well above a log name and offset.
  pub(crate) const LONGEST: usize = 300;

  /// Parses a mark from `text`.
  ///
  /// # Errors
  ///
  /// Returns an error when `text` is too long or lacks an `@`, a bare game log name, or an offset.
  pub(crate) fn parse(text: &str) -> Result<Self, String> {
    let refuse = || {
      format!(
        "'after' is no mark a log read answered: pass the `Mark:` line's text as given, at most {} characters",
        Self::LONGEST
      )
    };

    if text.len() > Self::LONGEST {
      return Err(refuse());
    }

    let (file, offset) = text.trim().rsplit_once('@').ok_or_else(refuse)?;
    let is_log_name: bool = file.starts_with(GameLogs::PREFIX)
      && Path::new(file)
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("log"))
      && !file.contains(['/', '\\'])
      && !file.contains("..");

    if !is_log_name {
      return Err(refuse());
    }

    Ok(Self {
      file: file.to_owned(),
      offset: offset.parse().map_err(|_| refuse())?,
    })
  }
}

impl fmt::Display for GameLogMark {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(formatter, "{}@{}", self.file, self.offset)
  }
}
