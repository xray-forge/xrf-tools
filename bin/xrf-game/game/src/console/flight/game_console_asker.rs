/// Who entered a console line: the drawer, which shows every line's answer in the order the lines were entered, or an
/// agent through the control endpoint, which is also handed its own answer as soon as it comes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum GameConsoleAsker {
  Drawer,
  Agent,
}
