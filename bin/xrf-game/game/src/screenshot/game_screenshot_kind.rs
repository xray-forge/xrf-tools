use crate::input::game_binding_press::GameBindingPress;

/// What a screenshot holds: the world alone, drawn again by the renderer's own screenshot with no overlay, no outline
/// of the inspected object and no layer over it (the developer's readouts, panels, bar, toast and notice all left
/// out), or the frame as the window presents it, the developer layer and what the tools draw into the view included.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum GameScreenshotKind {
  /// The world alone, as a player keeps it.
  #[default]
  Clean,
  /// The frame the window presents, the developer's tools and all.
  Tools,
}

impl GameScreenshotKind {
  /// Every kind, as the console names them.
  pub(crate) const ALL: [Self; 2] = [Self::Clean, Self::Tools];

  /// Its name, as the console's `screenshot` takes it and the metadata writes it.
  pub(crate) fn get_name(self) -> &'static str {
    match self {
      Self::Clean => "clean",
      Self::Tools => "tools",
    }
  }

  /// What it holds, as completion hints it.
  pub(crate) fn describe(self) -> &'static str {
    match self {
      Self::Clean => "the world alone",
      Self::Tools => "the frame as the window shows it, the tools in it",
    }
  }

  /// The kind named `name`, none for a name no kind has.
  pub(crate) fn of_name(name: &str) -> Option<Self> {
    Self::ALL.into_iter().find(|kind| kind.get_name() == name)
  }

  /// The kind a bound key's `press` takes, none for a press that is no screenshot or while the drawer is open
  /// (`is_drawer_open`), whose line has the keyboard: the frame with the tools while tools mode shows them
  /// (`is_tools`), else the world alone.
  pub(crate) fn of_key(press: GameBindingPress, is_drawer_open: bool, is_tools: bool) -> Option<Self> {
    if press != GameBindingPress::Screenshot || is_drawer_open {
      return None;
    }

    Some(if is_tools { Self::Tools } else { Self::Clean })
  }

  /// Whether the picture holds the developer layer and what the tools draw into the view.
  pub(crate) fn is_tools(self) -> bool {
    self == Self::Tools
  }
}
