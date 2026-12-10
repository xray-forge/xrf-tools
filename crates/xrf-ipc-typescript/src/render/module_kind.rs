/// Which of a plugin's command modules one is, by how what it wraps is reached.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ModuleKind {
  /// Typed commands, whose types Specta collects.
  Command,
  /// Commands answering raw bytes over IPC, declared by hand.
  RawCommand,
  /// Routes the loopback transport serves, declared by hand.
  BulkRoute,
}
