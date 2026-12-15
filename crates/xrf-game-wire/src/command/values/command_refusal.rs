use std::fmt;

/// Why a command's words or JSON are not values it takes, said in the words the console and the bridge answer with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandRefusal {
  /// The JSON was not an object of arguments by name.
  NotObject { command: String },
  /// A name the command takes no argument by, beside every name it does.
  Unknown {
    command: String,
    name: String,
    names: Vec<&'static str>,
  },
  /// A required argument was not given; `usage` is the command's whole usage.
  Missing {
    command: String,
    argument: &'static str,
    usage: String,
  },
  /// A word past the last the command takes.
  Extra { command: String, word: String },
  /// A value not of its argument's kind, as `expected` names it.
  Kind {
    argument: &'static str,
    expected: &'static str,
    given: String,
  },
  /// A switch's word that is neither `on` nor `off`.
  Switch { given: String },
  /// A word that is none of a choice's values.
  Choice {
    argument: &'static str,
    given: String,
    values: &'static [&'static str],
  },
  /// A word that is none of the values its host supplies now for a supplied argument (the levels of the game played).
  Supplied {
    argument: &'static str,
    given: String,
    values: Vec<String>,
  },
  /// A number past its argument's one declared bound, named alone (`above 0`, `at most 10`).
  Bound {
    argument: &'static str,
    given: String,
    bound: String,
  },
  /// A number past its argument's bounds.
  Bounds {
    argument: &'static str,
    given: String,
    min: String,
    max: String,
  },
  /// A word or text longer than its argument takes, in characters.
  Length {
    argument: &'static str,
    length: usize,
    most: usize,
  },
  /// Values checked against the signature that its arguments' type did not read: the type and its signature disagree.
  Read { command: String, error: String },
}

impl fmt::Display for CommandRefusal {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::NotObject { command } => write!(formatter, "{command}'s arguments must be an object"),
      Self::Unknown { command, name, names } if names.is_empty() => {
        write!(formatter, "{command} takes no argument {name}; it takes none")
      }
      Self::Unknown { command, name, names } => {
        write!(
          formatter,
          "{command} takes no argument {name}; it takes {}",
          names.join(", ")
        )
      }
      Self::Missing {
        command,
        argument,
        usage,
      } => write!(formatter, "{command} needs its {argument}: {command} {usage}"),
      Self::Extra { command, word } => write!(formatter, "'{word}' is past what {command} takes"),
      Self::Kind {
        argument,
        expected,
        given,
      } => write!(formatter, "{argument} is {expected}, not '{given}'"),
      Self::Switch { given } => write!(formatter, "'{given}' is neither on nor off"),
      Self::Choice {
        argument,
        given,
        values,
      } => write!(formatter, "'{given}' is no {argument}: one of {}", values.join(", ")),
      Self::Supplied {
        argument,
        given,
        values,
      } if values.is_empty() => {
        write!(formatter, "'{given}' is no {argument}: none is listed now")
      }
      Self::Supplied {
        argument,
        given,
        values,
      } => {
        write!(formatter, "'{given}' is no {argument}: one of {}", values.join(", "))
      }
      Self::Bound { argument, given, bound } => write!(formatter, "{argument} is {given}, past its bound {bound}"),
      Self::Bounds {
        argument,
        given,
        min,
        max,
      } => write!(formatter, "{argument} is {given}, past its bounds {min} to {max}"),
      Self::Length { argument, length, most } => {
        write!(formatter, "{argument} is {length} characters, past the {most} it takes")
      }
      Self::Read { command, error } => write!(formatter, "{command}'s arguments do not read: {error}"),
    }
  }
}

impl std::error::Error for CommandRefusal {}
