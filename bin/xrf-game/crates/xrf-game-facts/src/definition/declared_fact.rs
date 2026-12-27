use serde::Serialize;

use crate::value::fact_type::FactType;
use crate::value::fact_value::FactValue;

/// Fact as its definition declares it, with its default read.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct DeclaredFact {
  /// Name, which tables of facts serialize as the key.
  #[serde(skip)]
  pub name: String,
  pub r#type: FactType,
  /// Kind of the definitions its value names; `None` for every other type.
  pub kind: Option<String>,
  pub default: FactValue,
  /// Fingerprint of the definition it is read from (`DefinitionLoader::find_fingerprint`).
  #[serde(skip)]
  pub(crate) fingerprint: Option<u64>,
}
