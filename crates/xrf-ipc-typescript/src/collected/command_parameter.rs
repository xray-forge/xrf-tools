/// Parameter of a generated wrapper, with its type as a TypeScript expression.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CommandParameter {
  pub name: String,
  pub type_name: String,
}
