/// Where a read after a mark starts in a log, and what to say of it where the mark did not name this file's place.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct GameLogStart {
  /// The place the read starts at.
  pub(crate) offset: u64,
  /// Why it starts at the top instead of the mark's place, none where it starts there.
  pub(crate) note: Option<String>,
}
