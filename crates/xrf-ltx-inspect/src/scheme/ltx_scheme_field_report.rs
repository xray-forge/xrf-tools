use serde::Serialize;

use crate::resolved::LtxResolvedField;
use crate::scheme::LtxSchemeFieldDeclaration;

/// One row of a scheme report: a field's declaration and its resolved value.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LtxSchemeFieldReport {
  pub name: String,
  /// Declaration covering the field, absent when the scheme has none.
  pub declared: Option<LtxSchemeFieldDeclaration>,
  /// Resolved value, absent for a declared field the section does not hold.
  pub resolved: Option<LtxResolvedField>,
}
