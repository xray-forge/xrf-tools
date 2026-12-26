/// Hand-written argument of a command or route Specta cannot type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IpcArgument {
  pub name: &'static str,
  /// Type as a TypeScript expression.
  pub type_name: &'static str,
}
