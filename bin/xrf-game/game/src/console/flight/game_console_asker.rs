/// Who entered a console line: the drawer, which shows every line's answer in the order the lines were entered; the
/// developer's tools (the bar, a panel, the tools key), whose answers the drawer shows too and a toast while it is
/// shut; or an agent through the control endpoint, which is also handed its own answer as soon as it comes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum GameConsoleAsker {
  Drawer,
  Tools,
  Agent,
}
