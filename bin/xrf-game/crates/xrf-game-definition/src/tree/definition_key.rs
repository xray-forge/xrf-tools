use std::fmt::{self, Display, Formatter};

/// Kind and name that identify a definition, written `weapon.wpn_ak74`.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct DefinitionKey {
  pub kind: String,
  pub name: String,
}

impl Display for DefinitionKey {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    write!(formatter, "{}.{}", self.kind, self.name)
  }
}
