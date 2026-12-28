use minidump_unwind::CallStack;

/// Calls of a thread, the innermost first.
pub(crate) struct WalkedStack {
  pub(crate) calls: CallStack,
  /// Whether callers were left out past a limit of the walk.
  pub(crate) is_cut: bool,
}
