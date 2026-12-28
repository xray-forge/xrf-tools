use xray_ogf::OgfLodDefinitionChunk;
use xrf_collections::HashMap;

use crate::trees::level_tree_impostor_atlas::LevelTreeImpostorAtlas;

/// Impostors of a level's trees: the atlas, and the definition of each `MT_LOD` by visual index.
pub(crate) struct LevelTreeImpostors<'a> {
  pub(crate) atlas: &'a LevelTreeImpostorAtlas,
  pub(crate) lods: HashMap<u32, &'a OgfLodDefinitionChunk>,
}
