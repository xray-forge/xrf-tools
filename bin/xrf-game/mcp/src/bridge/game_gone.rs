/// What the bridge saw of a game that went: how it went, said as a sentence, and its process, whose log tells why.
pub(crate) struct GameGone {
  /// How it went: an exit and its code, or a closed connection.
  pub(crate) said: String,
  /// Its process id.
  pub(crate) process: u32,
}
