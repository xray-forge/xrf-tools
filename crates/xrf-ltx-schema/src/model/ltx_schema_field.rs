use xrf_collections::BTreeMap;

use crate::keyword::ltx_schema_keyword::LtxSchemaKeyword;
use crate::model::ltx_schema_presence::LtxSchemaPresence;
use crate::value::ltx_schema_type::LtxSchemaType;

/// Field that a schema declares.
#[derive(Clone, Debug, PartialEq)]
pub struct LtxSchemaField {
  /// Description for a person, empty when none is written.
  pub description: String,
  pub value: LtxSchemaType,
  pub presence: LtxSchemaPresence,
  /// Descriptions of the words that the field takes, those of a shared schema among them.
  pub enum_descriptions: BTreeMap<String, String>,
  /// Schemas whose fields join those beside this field, by the word it holds.
  pub mapping: BTreeMap<String, String>,
}

impl LtxSchemaField {
  /// Creates a field with neither descriptions nor a mapping.
  pub fn new(value: LtxSchemaType, presence: LtxSchemaPresence) -> Self {
    Self {
      description: String::new(),
      value,
      presence,
      enum_descriptions: BTreeMap::new(),
      mapping: BTreeMap::new(),
    }
  }

  /// Drops what `keyword` says of `word`.
  pub(crate) fn forget_word(&mut self, keyword: LtxSchemaKeyword, word: &str) {
    match keyword {
      LtxSchemaKeyword::EnumDescriptions => drop(self.enum_descriptions.remove(word)),
      LtxSchemaKeyword::Mapping => drop(self.mapping.remove(word)),
      _ => {}
    }
  }
}
