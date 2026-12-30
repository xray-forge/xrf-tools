use xrf_collections::BTreeMap;

use crate::model::ltx_schema_presence::LtxSchemaPresence;
use crate::value::ltx_schema_type::LtxSchemaType;

/// Field that a schema declares.
#[derive(Clone, Debug, PartialEq)]
pub struct LtxSchemaField {
  /// Description for a person, empty when none is written.
  pub description: String,
  pub value: LtxSchemaType,
  pub presence: LtxSchemaPresence,
  /// Schemas whose fields join those beside this field, by the word it holds.
  pub mapping: BTreeMap<String, String>,
}

impl LtxSchemaField {
  /// Creates a field with neither a description nor a mapping.
  pub fn new(value: LtxSchemaType, presence: LtxSchemaPresence) -> Self {
    Self {
      description: String::new(),
      value,
      presence,
      mapping: BTreeMap::new(),
    }
  }
}
