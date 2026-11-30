use std::fs;
use std::io::{Error as IoError, ErrorKind, Result as IoResult};
use std::path::{Path, PathBuf};

use xrf_utils::StagedFile;

use crate::screenshot::file::game_screenshot_place::GameScreenshotPlace;
use crate::screenshot::file::game_screenshot_time::GameScreenshotTime;

/// What a screenshot's file is named by, after X-Ray's `ss_<user>_<date>_(<level>)` with no user name and a sortable
/// date: its place's prefix, the local time it was asked at and the level shown, as
/// `ss_2026-11-30_14-03-22_(zaton).png`; a second shot in the same second takes `-2`, then `-3`, so none is ever
/// replaced, by this game or another writing beside it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct GameScreenshotName {
  /// Where it is filed, which gives its prefix.
  pub place: GameScreenshotPlace,
  /// When it was asked, on the machine's clock.
  pub time: GameScreenshotTime,
  /// The level shown, none while no game runs.
  pub level: Option<String>,
}

impl GameScreenshotName {
  /// How many names one second's shots may take before a write is refused: far past any burst.
  const MOST_NAMES: u32 = 1_000;

  /// What a staged file beside the screenshot is marked with.
  const STAGED: &'static str = "screenshot";

  /// Its file's name at `attempt`, counted from 1: the first carries no count, the rest `-<attempt>`.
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

  /// Writes `png` into `folder`, made where missing, under the first of its names no file holds, answering the path
  /// written. Nothing is ever replaced and no part-written file ever stands under a screenshot's name: the bytes are
  /// staged in a hidden sibling and synced, then linked under the name, which fails where any file holds it already,
  /// and the staged file is let go either way.
  ///
  /// # Errors
  ///
  /// Returns why the folder, the staged file or the link cannot be made, or that every name was taken.
  pub(crate) fn write(&self, folder: &Path, png: &[u8]) -> IoResult<PathBuf> {
    fs::create_dir_all(folder)?;

    let first: PathBuf = folder.join(self.format_file_name(1));
    let staged: StagedFile = StagedFile::stage(&first, &StagedFile::name_sibling(&first, Self::STAGED)?, png)?;

    for attempt in 1..=Self::MOST_NAMES {
      let path: PathBuf = folder.join(self.format_file_name(attempt));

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

  /// `level` as a file name carries it: anything but a letter, a digit, `-` and `_` turned to `_`, so no name of a
  /// level reaches outside the folder.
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
