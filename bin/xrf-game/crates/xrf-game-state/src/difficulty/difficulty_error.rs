use std::fmt::{self, Display, Formatter};

/// Reason a game cannot play the difficulties chosen.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DifficultyError {
  /// No definition declares a difficulty of this name. `closest` is a declared name it may be a misspelling of.
  Undeclared {
    difficulty: String,
    closest: Option<String>,
  },
  /// The difficulty has no preset of this name. `closest` is one it may be a misspelling of.
  MissingPreset {
    difficulty: String,
    preset: String,
    closest: Option<String>,
  },
  /// The value at `path` belongs to another difficulty, `owner`.
  Owned {
    difficulty: String,
    path: String,
    owner: String,
  },
  /// The values do not read, each for one of `problems`.
  Values { problems: Vec<String> },
}

impl Display for DifficultyError {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    let closest: &Option<String> = match self {
      Self::Undeclared { difficulty, closest } => {
        write!(formatter, "no definition declares a difficulty '{difficulty}'")?;

        closest
      }
      Self::MissingPreset {
        difficulty,
        preset,
        closest,
      } => {
        write!(formatter, "difficulty '{difficulty}' has no preset '{preset}'")?;

        closest
      }
      Self::Owned {
        difficulty,
        path,
        owner,
      } => {
        return write!(
          formatter,
          "difficulty '{difficulty}' cannot set '{path}', which is a value of '{owner}'"
        );
      }
      Self::Values { problems } => return formatter.write_str(&problems.join("; ")),
    };

    match closest {
      Some(closest) => write!(formatter, "; did you mean '{closest}'?"),
      None => Ok(()),
    }
  }
}
