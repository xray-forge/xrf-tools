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
  pub default: FactValue,
}
