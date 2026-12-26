use serde::Serialize;

/// Effect of a change on a session's value, the root every part derives from.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SessionRootChange {
  /// No input of the value changed, so the next snapshot shares it.
  Kept,
  /// An input changed and the plugin derived the value again.
  Derived,
  /// An input changed and the plugin is deriving the value in the background. The session shows the old value until a
  /// later event reports `Derived` or `Failed`.
  Deriving,
  /// An input changed and nothing derives the value again, so the session keeps the old one.
  Stale,
  /// Deriving the value again failed, so the session keeps its old snapshot.
  Failed { reason: String },
}
