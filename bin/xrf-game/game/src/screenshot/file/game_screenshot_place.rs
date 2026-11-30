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

  /// What the folder it is filed in is called where a reason names it.
  pub(crate) fn get_folder_name(self) -> &'static str {
    match self {
      Self::Screenshots => "screenshots",
      Self::Captures => "captures",
    }
  }
}
