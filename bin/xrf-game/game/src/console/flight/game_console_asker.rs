/// Who entered a console line: the drawer, which shows every line's answer in the order the lines were entered; the
/// developer's tools (the bar, a panel), whose answers the drawer shows too and a toast while it is shut; the tools'
/// keys (F10, Escape), whose `tools on|off` shows in the drawer and in a toast only where it failed, as the bar showing
/// or going says the rest; or an agent through the control endpoint, which is also handed its own answer as soon as it
/// comes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum GameConsoleAsker {
  Drawer,
  Tools,
  Key,
  Agent,
}
