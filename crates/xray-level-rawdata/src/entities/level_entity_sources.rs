use xray_spawn::{AlifeObject, LevelSpawnFile};

/// Inputs of an entity decompile.
#[derive(Clone, Copy, Debug, Default)]
pub struct LevelEntitySources<'a> {
  pub spawn: Option<&'a LevelSpawnFile>,
  pub respawn: Option<&'a LevelSpawnFile>,
  /// Game spawn objects on the level. When there are any, they replace the entities of `spawn` except its graph points,
  /// which a game spawn keeps as graph vertices.
  pub root: &'a [AlifeObject],
  /// Names of entities already decompiled into objects, which the Build cuts out of them again; left out of every list.
  pub folded: &'a [String],
}
