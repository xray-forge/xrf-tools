/// Departed game: how it went, as a sentence, and its process id, whose log says why.
pub(crate) struct GameGone {
  /// How it went: an exit with its code, or a closed connection.
  pub(crate) said: String,
  /// Process id.
  pub(crate) process: u32,
}
