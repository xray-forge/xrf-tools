/// How a reader meets a save that differs from the types reading it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StateReadMode {
  /// A field no type reads is skipped and one a type reads but the save lacks takes its default, both noted: a save
  /// from an older or newer game still loads.
  Tolerant,
  /// Either is an error, as a test reads, so a write and a read that drifted apart show.
  Strict,
}
