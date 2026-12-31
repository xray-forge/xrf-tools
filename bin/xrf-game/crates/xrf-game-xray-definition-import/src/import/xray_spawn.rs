use xray_chunk::{ChunkReader, InMemoryChunkDataSource};
use xray_spawn::{GameVertexId, Patrol, SpawnFile, SpawnGraphsChunk, SpawnPatrolsChunk, SpawnPlacedObjects};
use xrf_collections::HashMap;
use xrf_error::XrfResult;
use xrf_game_objects::EntityName;
use xrf_level_source::LevelSpawnRelease;

/// Contents that an import takes from a spawn file: the objects it places, its patrols and the graph that says where
/// they are; and from the configs, which of the objects never stay.
#[derive(Clone, Debug)]
pub(crate) struct XraySpawn {
  pub(crate) objects: SpawnPlacedObjects,
  pub(crate) patrols: Vec<Patrol>,
  pub(crate) graph: SpawnGraphsChunk,
  /// Objects that the script of a new game takes away before the player meets them, by name.
  pub(crate) released: HashMap<String, LevelSpawnRelease>,
}

impl XraySpawn {
  /// Reads the spawn file `bytes`, of whose objects a new game takes `released` away.
  ///
  /// # Errors
  ///
  /// Returns an error when the file's chunks do not read.
  pub(crate) fn read(bytes: Vec<u8>, released: HashMap<String, LevelSpawnRelease>) -> XrfResult<Self> {
    let chunks: Vec<ChunkReader<InMemoryChunkDataSource>> = ChunkReader::from_vec(bytes)?.read_children()?;

    Ok(Self {
      objects: SpawnFile::read_objects_from_chunks(&chunks)?,
      patrols: ChunkReader::find_required_by_id(&chunks, SpawnPatrolsChunk::CHUNK_ID)?
        .read_xr::<SpawnPatrolsChunk>()?
        .patrols,
      graph: SpawnFile::read_graphs_from_chunks(&chunks)?,
      released,
    })
  }

  /// Returns the name that definitions give each level, by the level's id.
  pub(crate) fn list_level_names(&self) -> HashMap<u8, String> {
    self
      .graph
      .levels
      .iter()
      .map(|level| (level.id, String::from(EntityName::new(&level.name).as_str())))
      .collect()
  }

  /// Returns the id of the level that `vertex` lies on; `None` for one that the graph lacks.
  pub(crate) fn find_vertex_level(&self, vertex: GameVertexId) -> Option<u8> {
    self
      .graph
      .vertices
      .get(vertex.get_index())
      .map(|vertex| vertex.level_id)
  }
}
