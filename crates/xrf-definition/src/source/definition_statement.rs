use xrf_ltx::{LtxValue, LtxValueField};

use crate::issue::definition_location::DefinitionLocation;
use crate::names::definition_key::DefinitionKey;
use crate::source::definition_operation::DefinitionOperation;

/// Field line of a definition file.
#[derive(Clone, Debug)]
pub(crate) struct DefinitionStatement {
  /// Field's whole path inside its definition, including the header's part: `fire.rate`.
  pub(crate) path: String,
  pub(crate) operation: DefinitionOperation,
  /// Value as written; an empty text when the operation takes none. A record only for
  /// [`DefinitionOperation::AppendRecord`].
  pub(crate) value: LtxValue,
  pub(crate) location: DefinitionLocation,
}

impl DefinitionStatement {
  /// Returns what the line does, one field at a time: `fire = { rate = 2 }` is `fire.rate = 2` from here on, which in a
  /// patch, `is_patch`, first clears `fire`.
  ///
  /// # Errors
  ///
  /// Returns the reason its record is refused, phrased with the field as its subject.
  pub(crate) fn split(self, is_patch: bool) -> Result<Vec<Self>, String> {
    let LtxValue::Record(_) = &self.value else {
      return Ok(vec![self]);
    };
    // Split for an added record too, whose number is not known yet, so its names are checked at its line.
    let fields: Vec<Self> = self.list_fields(&self.path)?;

    match self.operation {
      DefinitionOperation::Append => Ok(vec![Self {
        operation: DefinitionOperation::AppendRecord,
        ..self
      }]),
      DefinitionOperation::Set if is_patch => {
        let cleared: Self = Self {
          operation: DefinitionOperation::Replace,
          value: LtxValue::Text(String::new()),
          ..self
        };

        Ok([vec![cleared], fields].concat())
      }
      DefinitionOperation::Remove => Err(format!(
        "removes a whole record, which '<' does not do: unset it by its number, as '!{}.1'",
        self.path
      )),
      _ => Ok(fields),
    }
  }

  /// Returns a statement that sets each field of its record, at any depth, under `path`, or itself at `path` when its
  /// value is none.
  ///
  /// # Errors
  ///
  /// Returns the reason a field has no name, phrased with the record as its subject.
  pub(crate) fn list_fields(&self, path: &str) -> Result<Vec<Self>, String> {
    let LtxValue::Record(fields) = &self.value else {
      return Ok(vec![Self {
        path: String::from(path),
        operation: DefinitionOperation::Set,
        ..self.clone()
      }]);
    };
    let mut statements: Vec<Self> = Vec::new();

    for LtxValueField { name, value } in fields {
      DefinitionKey::check_path(name)?;

      let field: Self = Self {
        value: value.clone(),
        ..self.clone()
      };

      statements.extend(field.list_fields(&format!("{path}.{name}"))?);
    }

    Ok(statements)
  }
}
