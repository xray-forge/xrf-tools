use png::Compression;

/// Where a screenshot is filed, by who asked: the player's folder for the console's line, the key and the bar, or the
/// agents' captures folder for the bridge's capture, so an agent's many captures never fill the player's folder.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum GameScreenshotPlace {
  /// The player's screenshots, named after X-Ray's (`ss_...`).
  Screenshots,
  /// The bridge's captures (`capture_...`).
  #[cfg_attr(
    all(not(feature = "mcp"), not(test)),
    expect(dead_code, reason = "only the control endpoint files captures")
  )]
  Captures,
}

impl GameScreenshotPlace {
  /// What a file's name starts with.
  pub(crate) fn get_prefix(self) -> &'static str {
    match self {
      Self::Screenshots => "ss",
      Self::Captures => "capture",
    }
  }

  /// How hard its PNG is compressed, lossless either way. A player's screenshot is kept, so it takes png's balanced
  /// level, the smaller file: 13.7 MB of a 4K frame of Zaton in 1.7 s on the writer's thread. A capture is read once
  /// by an agent waiting on it and never kept, so it takes png's fast level: 17.3 MB in 44 ms; its fastest saved
  /// 7 ms more for a file 1.9 MB larger, no compression 25 ms more for one twice the size.
  pub(crate) fn get_compression(self) -> Compression {
    match self {
      Self::Screenshots => Compression::Balanced,
      Self::Captures => Compression::Fast,
    }
  }

  /// What the folder it is filed in is called where a reason names it.
  pub(crate) fn get_folder_name(self) -> &'static str {
    match self {
      Self::Screenshots => "screenshots",
      Self::Captures => "captures",
    }
  }
}
