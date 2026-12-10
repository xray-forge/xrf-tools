use crate::input::IpcArgument;

/// One raw command or bulk route as a registry declares it by hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IpcDeclaration {
  /// The command's wire name, or the route's name under its plugin.
  pub name: &'static str,
  pub arguments: &'static [IpcArgument],
}
