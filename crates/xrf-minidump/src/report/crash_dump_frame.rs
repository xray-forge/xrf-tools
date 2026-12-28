use serde::Serialize;

/// Call on a thread's stack.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CrashDumpFrame {
  /// File name of the module the address is in; `None` for an address in no module.
  pub module: Option<String>,
  /// Address, counted from the module's start.
  pub offset: u64,
  /// Function by the module's symbols.
  pub function: Option<String>,
  /// Source file, as the build recorded it.
  pub file: Option<String>,
  pub line: Option<u32>,
  /// Whether the compiler placed the call inside the next frame's function, so both share an address.
  pub is_inlined: bool,
  /// Whether the address was found by a search of the stack's memory, so the call may never have happened.
  pub is_guessed: bool,
}
