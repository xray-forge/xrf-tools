use std::path::PathBuf;
use std::time::Duration;

use xrf_game_save::SaveName;

/// A save written: its name and file, its size on disk and its body's before compression, the tick it was taken at
/// and how long it took from the ask.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct GameSaveWritten {
  pub(crate) name: SaveName,
  pub(crate) path: PathBuf,
  pub(crate) bytes: usize,
  pub(crate) raw_bytes: usize,
  pub(crate) tick: u64,
  pub(crate) elapsed: Duration,
}

impl GameSaveWritten {
  /// Describes the save as a console answer's lines: the name first, as a toast shows it alone.
  pub(crate) fn describe(&self) -> Vec<String> {
    vec![
      format!("Saved '{}'", self.name.as_str()),
      format!(
        "{:.1} KB, the state {:.1} KB before compression, taken at tick {} and written in {:.0?}",
        self.bytes as f64 / 1024.0,
        self.raw_bytes as f64 / 1024.0,
        self.tick,
        self.elapsed
      ),
      self.path.display().to_string(),
    ]
  }
}
