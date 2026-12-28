use serde::Serialize;

/// Result of the search for a module's symbols.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SymbolsState {
  /// The symbols of the module's own build named its frames.
  Found,
  /// No symbols were found.
  Missing,
  /// Only files of another build were found, and left unused, since they would give wrong names.
  Mismatched,
}
