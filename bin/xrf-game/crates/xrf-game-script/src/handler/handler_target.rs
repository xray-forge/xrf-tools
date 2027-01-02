use std::fmt::{self, Display, Formatter};

/// Handler that an override replaces.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum HandlerTarget {
  Name(String),
  /// The one that `module` has for `event` without a name.
  Unnamed {
    module: String,
    event: String,
  },
}

impl HandlerTarget {
  /// Creates the target of the handler without a name that `module` has for `event`.
  pub fn of_event(module: &str, event: &str) -> Self {
    Self::Unnamed {
      module: String::from(module),
      event: String::from(event),
    }
  }
}

impl From<&str> for HandlerTarget {
  fn from(name: &str) -> Self {
    Self::Name(String::from(name))
  }
}

impl Display for HandlerTarget {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    match self {
      Self::Name(name) => write!(formatter, "the handler '{name}'"),
      Self::Unnamed { module, event } => write!(formatter, "the handler without a name of '{event}' in '{module}'"),
    }
  }
}
