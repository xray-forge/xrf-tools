use serde::Serialize;
use xrf_ltx::LtxResolutionDiagnostic;

/// Dialect message about a root that still resolved: the serializable form of [`LtxResolutionDiagnostic`].
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LtxResolvedDiagnostic {
  pub section: String,
  /// Engine identity of the config the message is about, where the dialect named one.
  pub file: Option<String>,
  pub message: String,
  /// Engine behaviour for the same input, where it differs from reporting it.
  pub engine_behaviour: Option<String>,
}

impl From<&LtxResolutionDiagnostic> for LtxResolvedDiagnostic {
  fn from(diagnostic: &LtxResolutionDiagnostic) -> Self {
    Self {
      engine_behaviour: diagnostic.engine_behaviour.clone(),
      file: diagnostic.file.clone(),
      message: diagnostic.message.clone(),
      section: diagnostic.section.clone(),
    }
  }
}
