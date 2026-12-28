use serde::Serialize;

use crate::report::symbols_state::SymbolsState;

/// Executable or library that a stack of the dump passes through.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CrashDumpModule {
  /// File name.
  pub name: String,
  /// Id that the linker gave to the module and its symbols; `None` for a module without one.
  pub id: Option<String>,
  /// Whether this is the crashed program's executable.
  pub is_program: bool,
  pub symbols: SymbolsState,
  /// Whether the module's own file was found. Without it the callers of its functions on Windows are guessed.
  pub has_image: bool,
}
