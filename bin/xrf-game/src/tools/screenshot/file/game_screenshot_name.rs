use std::fs;
use std::io::{Error as IoError, ErrorKind, Result as IoResult};
use std::path::{Path, PathBuf};

use xrf_fs::StagedFile;

use crate::tools::screenshot::file::game_screenshot_place::GameScreenshotPlace;
use crate::tools::screenshot::file::game_screenshot_time::GameScreenshotTime;

/// Screenshot file name after X-Ray `ss_<user>_<date>_(<level>)`, without the user and with a sortable local date, such
/// as `ss_2026-11-30_14-03-22_(zaton).png`. Further shots in the same second take `-2`, `-3` and so on, so no file is
/// ever replaced.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct GameScreenshotName {
  /// Filing place, which gives the prefix.
  pub place: GameScreenshotPlace,
  /// Local machine time of the request.
  pub time: GameScreenshotTime,
  /// Shown level; `None` while no game runs.
  pub level: Option<String>,
}

impl GameScreenshotName {
  /// Maximum names tried per second before a write is refused, far past any burst.
  const MOST_NAMES: u32 = 1_000;

  /// Marker of the staged file beside the screenshot.
  const STAGED: &'static str = "screenshot";

  /// Formats the file name for `attempt`, counted from 1: the first has no count, the rest end in `-<attempt>`.
  pub(crate) fn format_file_name(&self, attempt: u32) -> String {
    let level: String = self
      .level
      .as_deref()
      .map(|level| format!("_({})", Self::format_level(level)))
      .unwrap_or_default();
    let count: String = if attempt > 1 {
      format!("-{attempt}")
    } else {
      String::new()
    };

    format!(
      "{}_{}{level}{count}.png",
      self.place.get_prefix(),
      self.time.format_stamp()
    )
  }

  /// Writes `png` into `directory`, created when missing, under the first free name and returns the path. The bytes are
  /// staged in a hidden sibling, synced, then hard-linked under the name, which fails if taken, so nothing is replaced
  /// and no partial file appears; the staged file is removed either way.
  ///
  /// # Errors
  ///
  /// Returns an error when the directory, staged file or link cannot be created, or every name is taken.
  pub(crate) fn write(&self, directory: &Path, png: &[u8]) -> IoResult<PathBuf> {
    fs::create_dir_all(directory)?;

    let first: PathBuf = directory.join(self.format_file_name(1));
    let staged: StagedFile = StagedFile::stage(&first, &StagedFile::name_sibling(&first, Self::STAGED)?, png)?;

    for attempt in 1..=Self::MOST_NAMES {
      let path: PathBuf = directory.join(self.format_file_name(attempt));

      match fs::hard_link(staged.get_staged_path(), &path) {
        Ok(()) => return Ok(path),
        Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
        Err(error) => return Err(error),
      }
    }

    Err(IoError::new(
      ErrorKind::AlreadyExists,
      format!("the {} names of that second are taken", Self::MOST_NAMES),
    ))
  }

  /// Formats `level` for a file name, replacing anything but letters, digits, `-` and `_` with `_` so it cannot leave
  /// the directory.
  fn format_level(level: &str) -> String {
    level
      .chars()
      .map(|character| {
        if character.is_ascii_alphanumeric() || matches!(character, '-' | '_') {
          character
        } else {
          '_'
        }
      })
      .collect()
  }
}
