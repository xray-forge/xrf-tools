/// Source of a console line, deciding where its answer shows. Drawer lines show in the drawer; tool lines also toast
/// while it is shut; key lines (F10, Escape, Pause) toast only on failure; screenshot and takeover lines always toast;
/// agent lines are also handed their answer at once.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum GameConsoleSource {
  Drawer,
  Tools,
  Key,
  Screenshot,
  Takeover,
  Agent,
}

impl GameConsoleSource {
  /// Returns the name the log uses.
  pub(crate) fn get_name(self) -> &'static str {
    match self {
      Self::Drawer => "the drawer",
      Self::Tools => "the tools",
      Self::Key => "a key",
      Self::Screenshot => "the screenshot key",
      Self::Takeover => "the takeover keys",
      Self::Agent => "the bridge",
    }
  }
}
