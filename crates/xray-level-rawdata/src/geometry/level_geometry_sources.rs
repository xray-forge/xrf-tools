use xray_chunk::ChunkDataSource;
use xray_gamemtl::GameMtlFile;
use xray_level::{LevelFile, LevelGeomSource, LevelHomFile, LevelSomFile, LevelVisualsChunk};
use xray_ogf::OgfFile;
use xray_spawn::LevelSpawnFile;
use xrf_collections::BTreeMap;

use crate::geometry::level_collision_index::LevelCollisionIndex;
use crate::geometry::level_decal_index::LevelDecalIndex;
use crate::instance::level_instance_library::LevelInstanceLibrary;
use crate::trees::level_tree_impostor_atlas::LevelTreeImpostorAtlas;

/// Inputs of a geometry decompile; files the level's directory may lack are optional.
pub struct LevelGeometrySources<'a, D: ChunkDataSource> {
  pub name: &'a str,
  pub level: &'a LevelFile,
  pub visuals: &'a LevelVisualsChunk,
  pub geom: &'a LevelGeomSource<D>,
  pub collision: Option<&'a mut LevelCollisionIndex>,
  pub hom: Option<&'a LevelHomFile>,
  pub som: Option<&'a LevelSomFile>,
  /// Wall marks, whose copies in the static geometry are dropped.
  pub decals: Option<&'a LevelDecalIndex>,
  /// Spawn list, whose ladders and breakables are folded back into objects.
  pub spawn: Option<&'a LevelSpawnFile>,
  /// Breakable parts by path in the level's directory, `meshes/brkbl#<N>.ogf`.
  pub breakable_parts: &'a BTreeMap<String, OgfFile>,
  /// Impostor atlas, from which the tree models' strips are cut.
  pub impostors: Option<&'a LevelTreeImpostorAtlas>,
  /// Library objects to look for in the static geometry.
  pub library: Option<&'a LevelInstanceLibrary>,
  /// Game materials that tell which faces of placed library objects are ladders or breakables, used where surfaces are
  /// not inferred. Without either, none folds into a placement.
  pub game_materials: Option<&'a GameMtlFile>,
}
