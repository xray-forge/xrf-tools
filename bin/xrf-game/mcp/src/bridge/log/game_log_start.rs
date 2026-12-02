/// Start of a read after a mark, with a note when the mark's offset could not be used.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct GameLogStart {
  /// Start offset.
  pub(crate) offset: u64,
  /// Reason the read starts at the top instead of the mark, if so.
  pub(crate) note: Option<String>,
}
