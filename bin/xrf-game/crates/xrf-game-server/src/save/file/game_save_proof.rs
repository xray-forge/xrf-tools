/// Comparison of a loaded state's digest with the one its save recorded. Only a provable save can be refused, as
/// another build or game data may digest differently.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GameSaveProof {
  /// Same digest, in a save of this clean build with the same spawn, level and keys.
  Proven,
  /// Same digest, in a save the game cannot prove: from a build with uncommitted changes, or of another origin.
  Kept,
  /// Another digest, as a save of another build, origin or game data may have, or a load that changed the state it
  /// read.
  Parted,
}
