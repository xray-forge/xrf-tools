/// One argument a registry declares by hand, for a command or route Specta cannot type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IpcArgument {
  pub name: &'static str,
  /// Its type as a TypeScript expression.
  pub type_name: &'static str,
}
