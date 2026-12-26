use serde::Serialize;

use crate::scheme::LtxSchemeFieldReport;

/// Report of one resolved section against its scheme, which may be inherited.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LtxSectionSchemeReport {
  /// Engine identity of the resolved entry point.
  pub entry: String,
  pub section: String,
  /// The `$scheme` the resolved section carries, absent when it carries none.
  pub scheme: Option<String>,
  /// Whether a scheme file declares that name; the verifier reports one that is undeclared.
  pub is_declared: bool,
  /// Whether the scheme refuses fields it does not name and requires those it does not mark optional.
  pub is_strict: bool,
  /// Ancestor that writes the binding, absent when it is not inherited.
  pub inherited_from: Option<String>,
  /// Every field the scheme declares and every field the section holds, merged.
  pub fields: Vec<LtxSchemeFieldReport>,
}
