use serde_json::{Map, Value};

use crate::command_argument::command_argument::CommandArgument;
use crate::command_presence::CommandPresence;
use crate::command_signature::CommandSignature;
use crate::values::command_refusal::CommandRefusal;
use crate::values::command_values::CommandValues;

/// Values read from a console line's words and written back.
impl CommandValues {
  /// Reads the values from `line`, the words after the command's name, giving each argument in order the words its kind
  /// takes.
  ///
  /// An optional or repeated argument that does not fit a word is skipped when a later argument takes that word, as
  /// `draw on` skips the kind. A word no argument takes is refused by the first that could have taken it.
  ///
  /// # Errors
  ///
  /// Refuses a word an argument does not take, a missing required argument, and a word past the last argument.
  pub fn read_words(signature: &CommandSignature, line: &str) -> Result<Self, CommandRefusal> {
    let command: String = signature.format_name();
    let words: Vec<&str> = line.split_whitespace().collect();
    let mut position: usize = 0;
    let mut values: Map<String, Value> = Map::new();

    for (index, argument) in signature.arguments.iter().enumerate() {
      let later: &[CommandArgument] = signature.arguments.get(index + 1..).unwrap_or_default();
      let is_taken_later = |left: &[&str]| {
        later
          .iter()
          .any(|argument| argument.read_words(&command, left, line).is_ok())
      };
      let value: Option<Value> = if argument.presence == CommandPresence::Repeated {
        let mut items: Vec<Value> = Vec::new();

        while let Some(left) = words.get(position..).filter(|left| !left.is_empty()) {
          match argument.read_words(&command, left, line) {
            Ok(item) => {
              items.push(item);
              position += argument.count_words(left.len());
            }
            Err(_) if is_taken_later(left) => break,
            Err(refusal) => return Err(refusal),
          }
        }

        Some(Value::Array(items))
      } else {
        match words.get(position..).filter(|left| !left.is_empty()) {
          None => argument.read_absent(signature)?,
          Some(left) => match argument.read_words(&command, left, line) {
            Ok(value) => {
              position += argument.count_words(left.len());

              Some(value)
            }
            Err(_) if argument.presence == CommandPresence::Optional && is_taken_later(left) => {
              argument.read_absent(signature)?
            }
            Err(refusal) => return Err(refusal),
          },
        }
      };

      if let Some(value) = value {
        values.insert(String::from(argument.name), value);
      }
    }

    if let Some(word) = words.get(position) {
      return Err(CommandRefusal::Extra {
        command,
        word: String::from(*word),
      });
    }

    Ok(Self { values })
  }

  /// Returns the words of the values after the command's name, in `signature`'s argument order.
  pub fn write_words(&self, signature: &CommandSignature) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();

    for argument in &signature.arguments {
      match (argument.presence, self.values.get(argument.name)) {
        (CommandPresence::Repeated, Some(Value::Array(items))) => {
          for item in items {
            argument.write_words(item, &mut words);
          }
        }
        (_, Some(value)) => argument.write_words(value, &mut words),
        (_, None) => {}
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
