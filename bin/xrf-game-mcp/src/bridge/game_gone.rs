/// Departed game: a sentence on how it went, and its process id, which finds its log.
pub(crate) struct GameGone {
  /// Sentence saying it exited, with the code, or that its connection closed.
  pub(crate) said: String,
  /// Process id.
  pub(crate) process: u32,
}
