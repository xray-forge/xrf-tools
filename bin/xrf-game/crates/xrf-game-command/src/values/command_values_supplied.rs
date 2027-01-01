use serde_json::Value;

use crate::command_kind::CommandKind;
use crate::command_signature::CommandSignature;
use crate::values::command_argument_error::CommandArgumentError;
use crate::values::command_values::CommandValues;

/// Checks against the lists a host supplies at run time.
impl CommandValues {
  /// Checks each supplied argument's word against the list `supplied` returns for its name (`levels`), and stores it as
  /// listed.
  ///
  /// Words match in any ASCII case when `is_any_case`, for typed lines, else exactly, for JSON. When `supplied` returns
  /// `None`, the word stays as given and the command checks it.
  ///
  /// # Errors
  ///
  /// Refuses a word that is not in its list, naming the listed values.
  pub fn hold_supplied(
    mut self,
    signature: &CommandSignature,
    supplied: &dyn Fn(&str) -> Option<Vec<String>>,
    is_any_case: bool,
  ) -> Result<Self, CommandArgumentError> {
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
