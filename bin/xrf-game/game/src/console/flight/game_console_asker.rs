/// Who entered a console line: the drawer, which shows every line's answer in the order the lines were entered; the
/// developer's tools (the bar, a panel), whose answers the drawer shows too and a toast while it is shut; a key (F10
/// and Escape's `tools on|off`, Escape's and Pause's `pause`), whose line shows in the drawer and in a toast only where
/// it failed, as what it switched shows the rest; the screenshot key and the takeover chord, whose lines show in the
/// drawer and always in a toast, as the person who pressed one has nothing else to read it by (a picture saved shows
/// nowhere, and a window playing nothing shows no change); or an agent through the control endpoint, which is also
/// handed its own answer as soon as it comes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum GameConsoleAsker {
  Drawer,
  Tools,
  Key,
  Screenshot,
  Takeover,
  Agent,
}

impl GameConsoleAsker {
  /// Who it is, as the log names who ran a line.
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
