use xrf_ltx::LtxKeyOperation;

use crate::issue::definition_location::DefinitionLocation;
use crate::source::definition_record::DefinitionRecord;
use crate::tree::definition_entry::DefinitionEntry;
use crate::tree::definition_key::DefinitionKey;

/// Field line of a definition file.
#[derive(Clone, Debug)]
pub(crate) struct DefinitionStatement {
  /// Field's whole path inside its definition, including the header's part: `fire.rate`.
  pub(crate) path: String,
  pub(crate) operation: LtxKeyOperation,
  /// Value as written; empty when the operation takes none.
  pub(crate) text: String,
  /// Whether the value stood in square brackets, as a list of a record on one line does.
  pub(crate) is_bracketed: bool,
  pub(crate) location: DefinitionLocation,
}

impl DefinitionStatement {
  /// Returns one statement for each field of a record written on one line, or the statement itself when it is none.
  ///
  /// `1 = { rate = 2 }` is `1.rate = 2` from here on. Only the brackets of a list are remembered, since the schema
  /// alone tells whether the field takes them.
  ///
  /// # Errors
  ///
  /// Returns the reason the record is refused, phrased with the field as its subject.
  pub(crate) fn split_record(self) -> Result<Vec<Self>, String> {
    if !DefinitionRecord::is_record(&self.text) {
      return Ok(vec![self]);
    }

    let record: DefinitionRecord<'_> = DefinitionRecord::parse(&self.text)?;

    if self.operation != LtxKeyOperation::Set {
      return Err(format!(
        "adds or removes a whole record, which '{}' does not do: write the record under its number",
        self.operation.as_prefix()
      ));
    }

    if !self.path.rsplit('.').next().is_some_and(DefinitionEntry::is_numbered) {
      return Err(String::from(
        "starts with a brace, which only a numbered record does: '1 = { name = value }'; a text takes quotes",
      ));
    }

    record
      .fields
      .iter()
      .map(|field| {
        DefinitionKey::check_path(field.name)?;

        Ok(Self {
          path: format!("{}.{}", self.path, field.name),
          operation: self.operation,
          text: String::from(field.text),
          is_bracketed: field.is_bracketed,
          location: self.location.clone(),
        })
      })
      .collect()
  }
}
