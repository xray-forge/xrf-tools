use std::fmt::{self, Display, Formatter};

/// Reason a fact is not set.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FactError {
  /// No definition declares a fact of this name. `closest` is a declared name it may be a misspelling of.
  Undeclared { fact: String, closest: Option<String> },
  /// The fact does not take the value.
  Value { fact: String, problem: String },
}

impl Display for FactError {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    match self {
      Self::Undeclared { fact, closest } => {
        write!(formatter, "no definition declares a fact '{fact}'")?;

        match closest {
          Some(closest) => write!(formatter, "; did you mean '{closest}'?"),
          None => Ok(()),
        }
      }
      Self::Value { fact, problem } => write!(formatter, "fact '{fact}': {problem}"),
    }
  }
}
