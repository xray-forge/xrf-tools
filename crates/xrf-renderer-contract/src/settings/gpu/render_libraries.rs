use serde::{Deserialize, Serialize};

/// Versions of the graphics libraries shipped beside the application.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderLibraries {
  /// File version of the DLSS runtime, for example `310.9.1.0`, or `None` when the build has no DLSS or the library is
  /// missing.
  pub dlss: Option<String>,
}
