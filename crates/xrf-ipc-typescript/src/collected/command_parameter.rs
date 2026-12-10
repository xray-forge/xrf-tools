/// One parameter of a generated wrapper: its name, and its type as TypeScript writes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CommandParameter {
  pub name: String,
  pub type_name: String,
}
