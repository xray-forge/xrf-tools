use serde_json::{Map, Value};

use crate::command_argument::command_argument::CommandArgument;
use crate::command_presence::CommandPresence;
use crate::command_signature::CommandSignature;
use crate::values::command_argument_error::CommandArgumentError;
use crate::values::command_values::CommandValues;
use crate::values::command_words::CommandWords;

/// Values read from a console line's words and written back.
impl CommandValues {
  /// Reads the values from `line`, the words after the command's name, giving each argument in order the words its kind
  /// takes.
  ///
  /// An optional or repeated argument that does not fit a word is skipped when a later argument takes that word, as
  /// `draw on` skips the kind. A number past the argument's bounds is skipped only for another number, as a text takes
  /// any word. A word no argument takes is refused by the first that could have taken it.
  ///
  /// An argument of one word may also be given by its name, anywhere in the line (`seed=7`), and is then
  /// not read by its place. A line whose command takes the rest of it is read by place alone.
  ///
  /// # Errors
  ///
  /// Refuses a word an argument does not take, a missing required argument, one given twice, and a word past the last
  /// argument.
  pub fn read_words(signature: &CommandSignature, line: &str) -> Result<Self, CommandArgumentError> {
    let command: String = signature.format_name();
    let CommandWords { named, placed: words } = CommandWords::split(signature, line)?;
    let is_named = |argument: &CommandArgument| named.iter().any(|(name, _)| *name == argument.name);
    let mut position: usize = 0;
    let mut values: Map<String, Value> = Map::new();

    for (index, argument) in signature.arguments.iter().enumerate() {
      let mut given: Vec<Value> = named
        .iter()
        .filter(|(name, _)| *name == argument.name)
        .map(|(_, word)| argument.read_words(&command, &[word], line))
        .collect::<Result<_, CommandArgumentError>>()?;
      let later: &[CommandArgument] = signature.arguments.get(index + 1..).unwrap_or_default();
      let is_taken_later = |left: &[&str], error: &CommandArgumentError| {
        later
          .iter()
          .filter(|argument| !argument.is_named && !is_named(argument))
          .find(|argument| argument.read_words(&command, left, line).is_ok())
          .is_some_and(|taker| taker.kind.is_number() || !error.is_past_bounds())
      };
      let value: Option<Value> = if argument.presence == CommandPresence::Repeated {
        while let Some(left) = words
          .get(position..)
          .filter(|left| !left.is_empty() && !argument.is_named)
        {
          match argument.read_words(&command, left, line) {
            Ok(item) => {
              given.push(item);
              position += argument.count_words(left.len());
            }
            Err(error) if is_taken_later(left, &error) => break,
            Err(error) => return Err(error),
          }
        }

        Some(Value::Array(given))
      } else if let Some(value) = given.pop() {
        if !given.is_empty() {
          return Err(CommandArgumentError::Twice {
            argument: argument.name,
          });
        }

        Some(value)
      } else {
        match words
          .get(position..)
          .filter(|left| !left.is_empty() && !argument.is_named)
        {
          None => argument.read_absent(signature)?,
          Some(left) => match argument.read_words(&command, left, line) {
            Ok(value) => {
              position += argument.count_words(left.len());

              Some(value)
            }
            Err(error) if argument.presence == CommandPresence::Optional && is_taken_later(left, &error) => {
              argument.read_absent(signature)?
            }
            Err(error) => return Err(error),
          },
        }
      };

      if let Some(value) = value {
        values.insert(String::from(argument.name), value);
      }
    }

    if let Some(word) = words.get(position) {
      return Err(CommandArgumentError::Extra {
        command,
        word: String::from(*word),
      });
    }

    Ok(Self { values })
  }

  /// Returns the words of the values after the command's name, in `signature`'s argument order.
  ///
  /// An argument is written by its name where the line takes it no other way: it is given only by name, or an argument
  /// left out before it would take or refuse its word. The rest of the line has no name, so where it starts with such a
  /// word (`5 apples` after a left-out count), no line gives these values back.
  pub fn write_words(&self, signature: &CommandSignature) -> Vec<String> {
    let command: String = signature.format_name();
    let mut words: Vec<String> = Vec::new();
    let mut absent: Vec<&CommandArgument> = Vec::new();

    for argument in &signature.arguments {
      let given: Vec<&Value> = match (argument.presence, self.values.get(argument.name)) {
        (CommandPresence::Repeated, Some(Value::Array(items))) => items.iter().collect(),
        (_, value) => value.into_iter().collect(),
      };

      if given.is_empty() && !argument.is_named {
        absent.push(argument);
      }

      for value in given {
        let mut written: Vec<String> = Vec::new();

        argument.write_words(value, &mut written);

        let is_by_name: bool = match written.as_slice() {
          [word] if argument.is_nameable() => {
            argument.is_named
              || absent.iter().any(|absent| {
                absent
                  .read_words(&command, &[word], word)
                  .map_or_else(|error| error.is_past_bounds(), |_| true)
              })
          }
          _ => false,
        };

        if is_by_name {
          words.extend(written.iter().map(|word| format!("{}={word}", argument.name)));
        } else {
          words.append(&mut written);
        }
      }
    }

    words
  }

  /// Returns the whole line of the values: the command's name, then their words (`weather set rain cut`).
  pub fn create_line(&self, signature: &CommandSignature) -> String {
    let mut words: Vec<String> = vec![signature.format_name()];

    words.extend(self.write_words(signature));

    words.join(" ")
  }
}
