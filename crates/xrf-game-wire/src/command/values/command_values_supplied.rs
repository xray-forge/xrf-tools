use serde_json::Value;

use crate::command::command_kind::CommandKind;
use crate::command::command_signature::CommandSignature;
use crate::command::values::command_refusal::CommandRefusal;
use crate::command::values::command_values::CommandValues;

/// Values held to the lists their host supplies at run time, which the model names and only the host fills.
impl CommandValues {
  /// These values with each supplied argument's word held to the list `supplied` gives by its name now (`levels`):
  /// matched in any case where `is_any_case`, as a line's words are read, else exactly, as JSON is, and held as the
  /// list spells it. Where `supplied` gives no list now (no game played), the word stays as given, for the command to
  /// check as it uses it.
  ///
  /// # Errors
  ///
  /// Refuses a word that is none of its list's values, naming them.
  pub fn hold_supplied(
    mut self,
    signature: &CommandSignature,
    supplied: &dyn Fn(&str) -> Option<Vec<String>>,
    is_any_case: bool,
  ) -> Result<Self, CommandRefusal> {
    for argument in &signature.arguments {
      let CommandKind::Supplied { list, .. } = argument.kind else {
        continue;
      };
      let Some(value) = self.values.get_mut(argument.name) else {
        continue;
      };
      let Some(listed) = supplied(list) else {
        continue;
      };
      let words: Vec<&mut Value> = match value {
        Value::Array(items) => items.iter_mut().collect(),
        word => vec![word],
      };

      for word in words {
        if let Value::String(given) = word {
          *word = argument.check_supplied(given, &listed, is_any_case)?;
        }
      }
    }

    Ok(self)
  }
}
