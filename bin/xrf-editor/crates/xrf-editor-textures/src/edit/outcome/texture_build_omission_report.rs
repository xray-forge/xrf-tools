use serde::Serialize;

/// Descriptor setting this build does not apply.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TextureBuildOmissionReport {
  /// SDK name of the related descriptor field.
  pub field: String,
  /// Reason the build does not apply it, for the user.
  pub reason: String,
}
