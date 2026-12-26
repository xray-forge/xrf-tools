/// Kind of a plugin's command module, by the way its calls travel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ModuleKind {
  /// Typed commands collected by Specta.
  Command,
  /// Commands returning raw bytes over IPC, declared by hand.
  RawCommand,
  /// Routes served by the loopback transport, declared by hand.
  BulkRoute,
}
