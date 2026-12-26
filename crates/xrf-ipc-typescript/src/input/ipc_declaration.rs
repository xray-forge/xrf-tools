use crate::input::IpcArgument;

/// Hand-written declaration of a raw command or bulk route.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IpcDeclaration {
  /// Wire name of the command, or the route's name under its plugin.
  pub name: &'static str,
  pub arguments: &'static [IpcArgument],
}
