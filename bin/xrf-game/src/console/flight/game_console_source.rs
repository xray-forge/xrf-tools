/// Source of a console line, deciding where its answer shows. Drawer lines show in the drawer; tool lines also toast
/// while it is shut; key lines (F10, Escape, Pause) and main menu lines toast only on failure; screenshot and takeover
/// lines always toast; agent lines are also handed their answer at once.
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
  /// Returns the name the log uses.
  pub fn get_name(self) -> &'static str {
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
}
