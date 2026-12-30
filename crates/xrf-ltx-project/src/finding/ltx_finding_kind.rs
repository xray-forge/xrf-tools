use serde::Serialize;

/// Kind of a finding.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum LtxFindingKind {
  /// A file that does not parse; the parser gives its line.
  Parse,
  /// A section that breaks its schema or names one that nothing declares, or a schema that is not declared validly.
  Schema,
  /// A dialect diagnostic, for a statement the engine loads and then silently ignores.
  Dialect,
  /// A section that names a parent the engine has not loaded yet, which it refuses to start on.
  Inheritance,
  /// An `#include` that reached no file, or a schema file.
  Include,
  /// Keys above the first section header, which no engine loads; not raised for a config with no section at all, which
  /// is a list read as data.
  RootKeys,
  /// An entry point that could not be resolved, so nothing reached through it was checked.
  Unreadable,
}

impl LtxFindingKind {
  /// Returns the label that introduces a finding of this kind in plain text.
  pub const fn get_label(self) -> &'static str {
    match self {
      Self::Parse => "Ltx parse error",
      Self::Schema => "Ltx schema error",
      Self::Dialect => "Ltx dialect finding",
      Self::Inheritance => "Ltx inheritance error",
      Self::Include => "Ltx include error",
      Self::RootKeys => "Ltx root keys",
      Self::Unreadable => "Ltx unreadable entry",
    }
  }
}
