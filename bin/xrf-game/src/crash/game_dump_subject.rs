/// Report that a dump of the run belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GameDumpSubject {
  /// The native crash that was just reported.
  Crash,
  /// The freeze that lasts.
  Freeze,
  /// The first panic, whose report follows once the run ends by it.
  Panic,
}
