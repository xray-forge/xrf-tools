use crate::command_argument::command_argument::CommandArgument;
use crate::command_kind::CommandKind;
use crate::command_signature::CommandSignature;
use crate::values::command_argument_error::CommandArgumentError;

/// Words of a line after its command's name, apart by how they are given.
pub(crate) struct CommandWords<'l> {
  /// Arguments given by name, each as its name and its value (`actor=bandit`).
  pub(crate) named: Vec<(&'l str, &'l str)>,
  /// Other words, which the arguments take by their places.
  pub(crate) placed: Vec<&'l str>,
}

impl<'l> CommandWords<'l> {
  /// Splits the words of `line`. All are placed when the command takes the rest of a line, which may hold any sign.
  ///
  /// # Errors
  ///
  /// Refuses a word that names no argument of a command that has some given only by name, unless one of them
  /// takes pairs.
  pub(crate) fn split(signature: &CommandSignature, line: &'l str) -> Result<Self, CommandArgumentError> {
    let arguments: &[CommandArgument] = &signature.arguments;
    let has_rest: bool = arguments
      .iter()
      .any(|argument| matches!(argument.kind, CommandKind::Rest { .. }));
    let mut words: Self = Self {
      named: Vec::new(),
      placed: Vec::new(),
    };

    for word in line.split_whitespace() {
      match word.split_once('=').filter(|_| !has_rest) {
        Some((name, value))
          if arguments
            .iter()
            .any(|argument| argument.name == name && argument.is_nameable()) =>
        {
          words.named.push((name, value));
        }
        Some((name, _))
          if arguments.iter().any(|argument| argument.is_named)
            && !arguments.iter().any(|argument| argument.takes_pairs) =>
        {
          return Err(CommandArgumentError::Unknown {
            command: signature.format_name(),
            name: String::from(name),
            names: arguments.iter().map(|argument| argument.name).collect(),
          });
        }
        _ => words.placed.push(word),
      }
    }

    Ok(words)
  }
}
