use serde::Serialize;

/// Reason a submesh produced no geometry.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum VisualSkipCause {
  /// The storage form is not supported, such as a shared vertex or index container outside the file.
  Unsupported,
  /// The geometry contradicts itself, such as a detail level reaching past its index buffer.
  Malformed,
}
