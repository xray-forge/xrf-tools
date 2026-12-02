use crate::input::game_binding_press::GameBindingPress;

/// Screenshot content: the world alone, redrawn by the renderer screenshot without overlays, outline or developer
/// layer, or the frame the window presents, with the developer layer and tool drawing.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum GameScreenshotKind {
  /// World alone, as a player keeps it.
  #[default]
  Clean,
  /// Presented window frame, developer tools included.
  Tools,
}

impl GameScreenshotKind {
  /// Every kind, as the console lists them.
  pub(crate) const ALL: [Self; 2] = [Self::Clean, Self::Tools];

  /// Returns the name console `screenshot` takes and the metadata writes.
  pub(crate) fn get_name(self) -> &'static str {
    match self {
      Self::Clean => "clean",
      Self::Tools => "tools",
    }
  }

  /// Returns the content description for completion hints.
  pub(crate) fn describe(self) -> &'static str {
    match self {
      Self::Clean => "the world alone",
      Self::Tools => "the frame as the window shows it, the tools in it",
    }
  }

  /// Returns the kind named `name`; `None` for an unknown name.
  pub(crate) fn of_name(name: &str) -> Option<Self> {
    Self::ALL.into_iter().find(|kind| kind.get_name() == name)
  }

  /// Returns the kind for a bound key `press`: `Tools` while tools mode shows them (`is_tools`), else `Clean`. `None`
  /// when the press is no screenshot or the drawer is open (`is_drawer_open`) and has the keyboard.
  pub(crate) fn of_key(press: GameBindingPress, is_drawer_open: bool, is_tools: bool) -> Option<Self> {
    if press != GameBindingPress::Screenshot || is_drawer_open {
      return None;
    }

    Some(if is_tools { Self::Tools } else { Self::Clean })
  }

  /// Returns whether the picture includes the developer layer and tool drawing.
  pub(crate) fn is_tools(self) -> bool {
    self == Self::Tools
  }
}
