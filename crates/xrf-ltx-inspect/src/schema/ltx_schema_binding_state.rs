use serde::Serialize;

/// Whether the schema that a section names is declared.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum LtxSchemaBindingState {
  Declared,
  /// No schema file declares the name, which verification reports.
  Undeclared,
  /// The name is not found, but a schema file does not read and may declare it, so verification skips the section.
  Unknown,
}
