use std::fmt;
use std::path::Path;

use crate::bridge::log::game_logs::GameLogs;

/// Where an earlier read of the game's log stopped: the log file's name and the place after the last whole line read.
/// An agent hands it back as `after` to read only the records logged since. Written `<file>@<place>`; an agent keeps
/// it as given.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct GameLogMark {
  /// The log's file name, bare.
  pub(crate) file: String,
  /// The place after the last whole line read, in bytes.
  pub(crate) offset: u64,
}

impl GameLogMark {
  /// How long a mark may be: a log's name and a place, well under this.
  pub(crate) const LONGEST: usize = 300;

  /// The mark `text` writes.
  ///
  /// # Errors
  ///
  /// Returns that `text` is no mark this bridge gave: too long, no `@`, no game log's bare name, or no place.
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
