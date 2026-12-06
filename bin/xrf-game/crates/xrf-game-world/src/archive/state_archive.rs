use xrf_game_objects::StateDigest;

use crate::archive::transient_kind::TransientKind;

/// A walk over the game's state naming every part, as Unreal's `FArchive` serializes, checksums or counts through one
/// `Serialize`: each part is either saved, which digests and saves cover, or transient for a reason. The state's walk
/// destructures each struct with every field named, so a new part does not build until it is listed one way or the
/// other, and digests, saves and their tests share one list.
pub trait StateArchive {
  /// `state`, named `name`, which saves and digests cover.
  fn save(&mut self, name: &'static str, state: &dyn StateDigest);

  /// The part named `name`, transient as `kind` says.
  fn skip(&mut self, name: &'static str, kind: TransientKind);
}
