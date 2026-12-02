use std::path::{Path, PathBuf};

use crate::directories::game_directories::GameDirectories;
use crate::screenshot::file::game_screenshot_place::GameScreenshotPlace;

/// Screenshot folders, one per place; each `None` when the game has no folder of its own to write in.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct GameScreenshotFolders {
  /// Player screenshots folder.
  pub screenshots: Option<PathBuf>,
  /// Bridge captures folder.
  pub captures: Option<PathBuf>,
}

impl GameScreenshotFolders {
  /// Returns the screenshot and capture folders of `directories`.
  pub(crate) fn of(directories: &GameDirectories) -> Self {
    Self {
      screenshots: directories.get_screenshots_directory(),
      captures: directories.get_captures_directory(),
    }
  }

  /// Returns the folder for `place`, or why there is none.
  pub(crate) fn get(&self, place: GameScreenshotPlace) -> Result<&Path, String> {
    let folder: Option<&PathBuf> = match place {
      GameScreenshotPlace::Screenshots => self.screenshots.as_ref(),
      GameScreenshotPlace::Captures => self.captures.as_ref(),
    };

    folder.map(PathBuf::as_path).ok_or_else(|| {
      format!(
        "the game has no folder of its own to write {} to",
        place.get_folder_name()
      )
    })
  }
}
