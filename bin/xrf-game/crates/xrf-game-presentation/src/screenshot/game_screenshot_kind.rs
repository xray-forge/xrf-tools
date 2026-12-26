use serde::{Deserialize, Serialize};

/// Content of a screenshot. Its serde name, which `screenshot` takes, equals [`Self::get_name`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GameScreenshotKind {
  /// World alone, drawn again by the renderer without overlays, outline or the egui overlay.
  #[default]
  Clean,
  /// Frame the window presents, with the overlay and the developer tools.
  Tools,
}

impl GameScreenshotKind {
  /// Every kind, in console order.
  pub const ALL: [Self; 2] = [Self::Clean, Self::Tools];

  /// Returns the name `screenshot` takes and the metadata holds.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::Clean => "clean",
      Self::Tools => "tools",
    }
  }

  /// Returns the description for completion hints.
  pub(crate) fn describe(self) -> &'static str {
    match self {
      Self::Clean => "the world alone",
      Self::Tools => "the frame as the window shows it, the tools in it",
    }
  }

  /// Returns the kind the screenshot key takes: `Tools` in tools mode (`is_tools`), else `Clean`.
  pub(crate) fn of_key(is_tools: bool) -> Self {
    if is_tools { Self::Tools } else { Self::Clean }
  }

  /// Returns whether the picture includes the overlay and tool drawing.
  pub fn is_tools(self) -> bool {
    self == Self::Tools
  }
}
