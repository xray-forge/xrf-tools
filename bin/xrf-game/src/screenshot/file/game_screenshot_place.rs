use png::Compression;

/// Screenshot filing place by requester: the player directory for the console, key and bar, or the captures directory
/// for bridge captures, so agent captures never fill the player directory.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum GameScreenshotPlace {
  /// Player screenshots, named after X-Ray (`ss_...`).
  Screenshots,
  /// Bridge captures (`capture_...`).
  Captures,
}

impl GameScreenshotPlace {
  /// Returns the file name prefix.
  pub(crate) fn get_prefix(self) -> &'static str {
    match self {
      Self::Screenshots => "ss",
      Self::Captures => "capture",
    }
  }

  /// Returns the lossless PNG compression level. Player screenshots are kept, so they use the balanced level (13.7 MB
  /// for a 4K Zaton frame in 1.7 s); captures are read once, so they use the fast level (17.3 MB in 44 ms).
  pub(crate) fn get_compression(self) -> Compression {
    match self {
      Self::Screenshots => Compression::Balanced,
      Self::Captures => Compression::Fast,
    }
  }

  /// Returns the directory name used in reasons.
  pub(crate) fn get_directory_name(self) -> &'static str {
    match self {
      Self::Screenshots => "screenshots",
      Self::Captures => "captures",
    }
  }
}
