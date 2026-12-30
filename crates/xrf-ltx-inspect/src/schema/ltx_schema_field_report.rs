use serde::Serialize;

use crate::resolved::LtxResolvedField;
use crate::schema::LtxSchemaFieldDeclaration;

/// One row of a schema report: what the schema says of a field, and the field's resolved value.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LtxSchemaFieldReport {
  pub name: String,
  /// Absent when no schema describes the field.
  pub declared: Option<LtxSchemaFieldDeclaration>,
  /// Absent for a described field the section does not hold.
  pub resolved: Option<LtxResolvedField>,
  /// Problems of the field as verification finds them, each phrased with the field as its subject.
  pub issues: Vec<String>,
}
