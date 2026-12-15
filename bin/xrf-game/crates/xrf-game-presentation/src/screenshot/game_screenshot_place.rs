/// Screenshot filing place by requester: the player directory for the console, key and bar, or the captures directory
/// for bridge captures, so agent captures never fill the player directory.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GameScreenshotPlace {
  /// Player screenshots, named after X-Ray (`ss_...`).
  Screenshots,
  /// Bridge captures (`capture_...`).
  Captures,
}

impl GameScreenshotPlace {
  /// Returns the file name prefix.
  pub fn get_prefix(self) -> &'static str {
    match self {
      Self::Screenshots => "ss",
      Self::Captures => "capture",
    }
  }

  /// Returns the directory name used in reasons.
  pub fn get_directory_name(self) -> &'static str {
    match self {
      Self::Screenshots => "screenshots",
      Self::Captures => "captures",
    }
  }
}
