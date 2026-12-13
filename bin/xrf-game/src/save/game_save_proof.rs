/// What a load's digest says of the state it read, against the digest the save recorded: proven where the game can
/// prove it, else kept or parted, which tells but refuses nothing, as another build or game data may digest apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GameSaveProof {
  /// Made by this clean build with the same spawn, level and keys, read back to its digest and loaded as read.
  Proven,
  /// Read back to its digest and loaded as read, though the game cannot prove it: a build with uncommitted changes, or
  /// another origin.
  Kept,
  /// Read back to another digest, which a save of another build, origin or game data may, or loaded as another state
  /// than was read.
  Parted,
}
