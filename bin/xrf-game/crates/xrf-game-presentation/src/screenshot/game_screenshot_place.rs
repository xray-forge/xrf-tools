/// Location of screenshot files, separate for the player and the bridge so agents' captures never fill the player's
/// directory.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GameScreenshotPlace {
  /// Player's screenshots, prefixed as X-Ray's (`ss_...`).
  Screenshots,
  /// Bridge's captures (`capture_...`).
  Captures,
}

impl GameScreenshotPlace {
  /// Returns the prefix of the file name.
  pub fn get_prefix(self) -> &'static str {
    match self {
      Self::Screenshots => "ss",
      Self::Captures => "capture",
    }
  }

  /// Returns the name of the directory for messages.
  pub fn get_directory_name(self) -> &'static str {
    match self {
      Self::Screenshots => "screenshots",
      Self::Captures => "captures",
    }
  }
}
