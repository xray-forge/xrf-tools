use xrf_ltx::{LtxKeyOperation, LtxValue, LtxValueField};

use crate::issue::definition_location::DefinitionLocation;
use crate::tree::definition_key::DefinitionKey;

/// Field line of a definition file.
#[derive(Clone, Debug)]
pub(crate) struct DefinitionStatement {
  /// Field's whole path inside its definition, including the header's part: `fire.rate`.
  pub(crate) path: String,
  pub(crate) operation: LtxKeyOperation,
  /// Value as written; an empty text when the operation takes none.
  pub(crate) value: LtxValue,
  pub(crate) location: DefinitionLocation,
}

impl DefinitionStatement {
  /// Returns one statement for each field of a record, at any depth, or the statement itself when its value is none.
  ///
  /// `fire = { rate = 2 }` is `fire.rate = 2` from here on, so nothing after the parsing tells them apart.
  ///
  /// # Errors
  ///
  /// Returns the reason the record is refused, phrased with the field as its subject.
  pub(crate) fn split_record(self) -> Result<Vec<Self>, String> {
    let Self {
      path,
      operation,
      value: LtxValue::Record(fields),
      location,
    } = self
    else {
      return Ok(vec![self]);
    };

    if operation != LtxKeyOperation::Set {
      return Err(format!(
        "adds or removes a whole record, which '{}' does not do: write the record under its number",
        operation.as_prefix()
      ));
    }

    let mut statements: Vec<Self> = Vec::new();

    for LtxValueField { name, value } in fields {
      DefinitionKey::check_path(&name)?;

      statements.extend(
        Self {
          path: format!("{path}.{name}"),
          operation,
          value,
          location: location.clone(),
        }
        .split_record()?,
      );
    }

    Ok(statements)
  }
}
