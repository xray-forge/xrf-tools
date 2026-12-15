use std::path::{Path, PathBuf};

use crate::directories::game_directories::GameDirectories;
use crate::tools::screenshot::file::game_screenshot_place::GameScreenshotPlace;

/// Screenshot directories, one per place; each `None` when the game has no directory of its own to write in.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct GameScreenshotDirectories {
  /// Player screenshots directory.
  pub screenshots: Option<PathBuf>,
  /// Bridge captures directory.
  pub captures: Option<PathBuf>,
}

impl GameScreenshotDirectories {
  /// Returns the screenshot and capture directories of `directories`.
  pub(crate) fn of(directories: &GameDirectories) -> Self {
    Self {
      screenshots: directories.get_screenshots_directory(),
      captures: directories.get_captures_directory(),
    }
  }

  /// Returns the directory for `place`, or why there is none.
  pub(crate) fn get(&self, place: GameScreenshotPlace) -> Result<&Path, String> {
    let directory: Option<&PathBuf> = match place {
      GameScreenshotPlace::Screenshots => self.screenshots.as_ref(),
      GameScreenshotPlace::Captures => self.captures.as_ref(),
    };

    directory.map(PathBuf::as_path).ok_or_else(|| {
      format!(
        "the game has no directory of its own to write {} to",
        place.get_directory_name()
      )
    })
  }
}
