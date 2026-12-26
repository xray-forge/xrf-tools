use std::io::{Error as IoError, ErrorKind, Result as IoResult};
use std::path::{Path, PathBuf};

use xrf_fs::StagedFile;
use xrf_game_presentation::GameScreenshotPlace;

use crate::screenshot::file::game_screenshot_time::GameScreenshotTime;

/// Screenshot file name with a sortable local date, such as `ss_2026-11-30_14-03-22_(zaton).png`.
///
/// It follows X-Ray's `ss_<user>_<date>_(<level>)` without the user. Further shots in the same second end in `-2`, `-3`
/// and so on, so no file is replaced.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct GameScreenshotName {
  /// Filing place, which sets the prefix.
  pub(crate) place: GameScreenshotPlace,
  /// Local machine time of the request.
  pub(crate) time: GameScreenshotTime,
  /// Shown level; `None` while no game runs.
  pub(crate) level: Option<String>,
}

impl GameScreenshotName {
  /// Limit of names tried for one second before the write is refused.
  const MOST_NAMES: u32 = 1_000;

  /// Marker of the staged file beside the screenshot.
  const STAGED: &'static str = "screenshot";

  /// Formats the file name for `attempt`, counted from 1; later attempts end in `-<attempt>`.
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

  /// Writes `png` into `directory`, created when missing, under the first free name, and returns the path.
  ///
  /// The bytes are staged in a hidden sibling, synced and hard-linked under the name. A link fails when the name is
  /// taken, so nothing is replaced and no partial file appears. The staged file is always removed.
  ///
  /// # Errors
  ///
  /// Returns an error when the directory, staged file or link cannot be created, or every name is taken.
  pub(crate) fn write(&self, directory: &Path, png: &[u8]) -> IoResult<PathBuf> {
    xrf_fs::create_dir_all(directory)?;

    let first: PathBuf = directory.join(self.format_file_name(1));
    let staged: StagedFile = StagedFile::stage(&first, &StagedFile::name_sibling(&first, Self::STAGED)?, png)?;

    for attempt in 1..=Self::MOST_NAMES {
      let path: PathBuf = directory.join(self.format_file_name(attempt));

      match xrf_fs::hard_link(staged.get_staged_path(), &path) {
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

  /// Formats `level` for a file name, replacing anything but letters, digits, `-` and `_` with `_`, so it cannot leave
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
