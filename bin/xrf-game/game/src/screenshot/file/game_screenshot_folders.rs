use std::path::{Path, PathBuf};

use crate::directories::game_directories::GameDirectories;
use crate::screenshot::file::game_screenshot_place::GameScreenshotPlace;

/// The folders screenshots are filed in, one a place, each none where the game has no folder of its own to write in.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct GameScreenshotFolders {
  /// The player's screenshots.
  pub screenshots: Option<PathBuf>,
  /// The bridge's captures.
  pub captures: Option<PathBuf>,
}

impl GameScreenshotFolders {
  /// The folders `directories` keep the game's screenshots and captures in.
  pub(crate) fn of(directories: &GameDirectories) -> Self {
    Self {
      screenshots: directories.get_screenshots_directory(),
      captures: directories.get_captures_directory(),
    }
  }

  /// The folder `place` files a screenshot in, or why there is none.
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
