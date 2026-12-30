use serde::Serialize;

use crate::schema::{LtxSchemaBinding, LtxSchemaFieldReport};

/// Report of one resolved section against the schema it takes.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LtxSectionSchemaReport {
  /// Engine identity of the resolved entry point.
  pub entry: String,
  pub section: String,
  /// Absent when the section takes no schema.
  pub schema: Option<LtxSchemaBinding>,
  /// Problems of the section as a whole, each phrased with the section as its subject.
  pub issues: Vec<String>,
  /// Every field the schema names, then the others the section holds.
  pub fields: Vec<LtxSchemaFieldReport>,
}
