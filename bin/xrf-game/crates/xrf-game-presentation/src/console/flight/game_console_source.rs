use xrf_game_state::GameCommandSource;

/// Source of a console line, which decides where its answer shows.
///
/// Every line shows in the drawer, and some sources also toast while it is shut (`GameConsoleShown::create_toast`).
/// Agent lines also get their answer at once.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GameConsoleSource {
  Drawer,
  Tools,
  Key,
  Menu,
  Screenshot,
  Save,
  Takeover,
  Agent,
}

impl GameConsoleSource {
  /// Returns the name used in the log.
  pub(crate) fn get_name(self) -> &'static str {
    match self {
      Self::Drawer => "the drawer",
      Self::Tools => "the tools",
      Self::Key => "a key",
      Self::Menu => "the menu",
      Self::Screenshot => "the screenshot key",
      Self::Save => "the quick save and load keys",
      Self::Takeover => "the takeover keys",
      Self::Agent => "the bridge",
    }
  }

  /// Returns the word the drawer puts before the line (`bridge> pause on`), or `None` for the drawer's own lines.
  pub fn get_tag(self) -> Option<&'static str> {
    match self {
      Self::Drawer => None,
      Self::Tools => Some("tools"),
      Self::Key => Some("key"),
      Self::Menu => Some("menu"),
      Self::Screenshot => Some("screenshot"),
      Self::Save => Some("save"),
      Self::Takeover => Some("takeover"),
      Self::Agent => Some("bridge"),
    }
  }
}

/// Sender of a line's commands: a person's keys and menus act for the player.
impl From<GameConsoleSource> for GameCommandSource {
  fn from(source: GameConsoleSource) -> Self {
    match source {
      GameConsoleSource::Drawer => Self::Console,
      GameConsoleSource::Tools | GameConsoleSource::Agent => Self::Tools,
      GameConsoleSource::Key
      | GameConsoleSource::Menu
      | GameConsoleSource::Screenshot
      | GameConsoleSource::Save
      | GameConsoleSource::Takeover => Self::Player,
    }
  }
}
