use serde::Serialize;

/// Role of a config in its project.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum LtxInventoryRole {
  /// Included by no other config, so it resolves on its own.
  EntryPoint,
  /// Reached only through another config's `#include`; `included_by` names which.
  Included,
  /// A scheme declaration, whatever else it is; it is not itself verified against schemes.
  SchemeFile,
  /// A patch for another config, as the dialect identified it.
  Attachment,
}
