use std::fs::File;
use std::io::Write;
use std::path::Path;

use serde::{Deserialize, Serialize};
use xrf_chunk::{ChunkDataSource, ChunkReader, ChunkWriter};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{StagedFile, UnpackedDirectory};
use xrf_ltx::DirectoryImportExport;

use crate::chunks::spawn_alife_spawns_chunk::SpawnALifeSpawnsChunk;
use crate::chunks::spawn_artefact_spawns_chunk::SpawnArtefactSpawnsChunk;
use crate::chunks::spawn_graphs_chunk::SpawnGraphsChunk;
use crate::chunks::spawn_header_chunk::SpawnHeaderChunk;
use crate::chunks::spawn_patrols_chunk::SpawnPatrolsChunk;
use crate::data::alife::alife_object::AlifeObject;
use crate::data::alife::alife_object_inherited::AlifeObjectInherited;
use crate::data::alife::placed::spawn_level_arrival::SpawnLevelArrival;
use crate::data::alife::placed::spawn_level_objects::SpawnLevelObjects;
use crate::data::alife::placed::spawn_placed_object::SpawnPlacedObject;
use crate::data::alife::placed::spawn_placed_objects::SpawnPlacedObjects;
use crate::data::alife::placed::spawn_skipped_object::SpawnSkippedObject;
use crate::data::graph::level_view::graph_vertex_levels::GraphVertexLevels;
use crate::data::graph::level_view::spawn_level_graph::SpawnLevelGraph;
use crate::data::graph::level_view::spawn_level_graph_point::SpawnLevelGraphPoint;
use crate::data::patrols::patrol::Patrol;

/// A game spawn file such as `all.spawn`: chunks 0 to 4 hold the header, the alife spawns, the artefact spawns, the
/// patrols and the game graph.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpawnFile {
  pub header: SpawnHeaderChunk,
  pub alife_spawn: SpawnALifeSpawnsChunk,
  pub artefact_spawn: SpawnArtefactSpawnsChunk,
  pub patrols: SpawnPatrolsChunk,
  pub graphs: SpawnGraphsChunk,
}

impl SpawnFile {
  /// The files a set unpacks into.
  pub const UNPACKED_FILE_NAMES: [&'static str; 12] = [
    "alife_spawns.ltx",
    "artefact_spawns.ltx",
    "graphs_cross_tables.gct",
    "graphs_edges.ltx",
    "graphs_header.ltx",
    "graphs_levels.ltx",
    "graphs_points.ltx",
    "graphs_vertices.ltx",
    SpawnHeaderChunk::UNPACKED_FILE_NAME,
    "patrol_links.ltx",
    "patrol_points.ltx",
    "patrols.ltx",
  ];

  /// Read spawn file from provided path.
  pub fn read_from_path<P: AsRef<Path>>(path: &P) -> XrfResult<Self> {
    Self::read_from_file(File::open(path)?)
  }

  /// Read spawn file from file.
  pub fn read_from_file(file: File) -> XrfResult<Self> {
    Self::read_from_chunk(&mut ChunkReader::from_file(file)?)
  }

  /// Reads from a chunk reader over any data source.
  ///
  /// The route an archived entry takes: a volume holds no file to slice, only bytes.
  pub fn read_from_chunk<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let chunks: Vec<ChunkReader<D>> = reader.read_children()?;

    Self::read_from_chunks(&chunks)
  }

  /// Read spawn file from chunks.
  pub fn read_from_chunks<D: ChunkDataSource>(chunks: &[ChunkReader<D>]) -> XrfResult<Self> {
    XrfError::ensure_length(chunks, 5, "Spawn file root chunks")?;

    let spawn_file: Self = Self {
      header: ChunkReader::find_required_by_id(chunks, SpawnHeaderChunk::CHUNK_ID)?.read_xr()?,
      alife_spawn: ChunkReader::find_required_by_id(chunks, SpawnALifeSpawnsChunk::CHUNK_ID)?.read_xr()?,
      artefact_spawn: ChunkReader::find_required_by_id(chunks, SpawnArtefactSpawnsChunk::CHUNK_ID)?.read_xr()?,
      patrols: ChunkReader::find_required_by_id(chunks, SpawnPatrolsChunk::CHUNK_ID)?.read_xr()?,
      graphs: ChunkReader::find_required_by_id(chunks, SpawnGraphsChunk::CHUNK_ID)?.read_xr()?,
    };

    spawn_file.ensure_header_counts()?;

    Ok(spawn_file)
  }

  /// Refuse a header whose object and level counts are not what the file holds, as the engine sizes its registries by
  /// them.
  fn ensure_header_counts(&self) -> XrfResult {
    XrfError::ensure_length(
      &self.alife_spawn.objects,
      self.header.objects_count as usize,
      "Spawn file objects",
    )?;
    XrfError::ensure_equal(
      self.header.levels_count,
      u32::from(self.graphs.header.levels_count),
      "Spawn header level count",
    )
  }

  /// Refuses a file the engine would refuse or misread: a spawn graph GUID other than the graph's
  /// (`CALifeSpawnRegistry::load`), or a graph [`SpawnGraphsChunk::ensure_engine_layout`] refuses.
  ///
  /// # Errors
  ///
  /// Returns an error naming the first disagreement.
  pub fn ensure_engine_agreement(&self) -> XrfResult {
    if self.header.graph_guid != self.graphs.header.guid {
      return Err(XrfError::invalid(format!(
        "The spawn names game graph {}, but holds graph {}",
        self.header.graph_guid, self.graphs.header.guid
      )));
    }

    self.graphs.ensure_engine_layout()
  }

  /// Read only the game graphs chunk of the spawn file by provided path.
  ///
  /// Unlike [`Self::read_from_path`], ALife, artefact spawn and patrol chunks are not parsed at all.
  /// Consumers that only need the level roster stay readable on spawn files containing ALife object
  /// classes without a CLSID mapping, and skip the bulk of the file.
  pub fn read_graphs_from_path<P: AsRef<Path>>(path: &P) -> XrfResult<SpawnGraphsChunk> {
    Self::read_graphs_from_file(File::open(path)?)
  }

  /// Read only the game graphs chunk of the spawn file from file.
  pub fn read_graphs_from_file(file: File) -> XrfResult<SpawnGraphsChunk> {
    Self::read_graphs_from_chunk(&mut ChunkReader::from_file(file)?)
  }

  /// Read only the game graphs chunk from a reader over any data source.
  ///
  /// The route an archived spawn file takes: a volume holds no file to slice, only bytes.
  pub fn read_graphs_from_chunk<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<SpawnGraphsChunk> {
    let chunks: Vec<ChunkReader<D>> = reader.read_children()?;

    Self::read_graphs_from_chunks(&chunks)
  }

  /// Read only the game graphs chunk of the spawn file from chunks.
  pub fn read_graphs_from_chunks<D: ChunkDataSource>(chunks: &[ChunkReader<D>]) -> XrfResult<SpawnGraphsChunk> {
    ChunkReader::find_required_by_id(chunks, SpawnGraphsChunk::CHUNK_ID)?.read_xr()
  }

  /// Reads which level each game vertex stands on out of a spawn file's root chunks, and nothing else of the graph.
  ///
  /// # Errors
  ///
  /// Returns an error when the graph chunk is missing or its head cannot be read.
  pub(crate) fn read_vertex_levels_from_chunks<D: ChunkDataSource>(
    chunks: &[ChunkReader<D>],
  ) -> XrfResult<GraphVertexLevels> {
    GraphVertexLevels::read(&mut ChunkReader::find_required_by_id(
      chunks,
      SpawnGraphsChunk::CHUNK_ID,
    )?)
  }

  /// Reads every alife object a spawn file places, with its level, reading only the objects chunk and the graph header.
  /// Objects no reader handles are skipped with a reason.
  ///
  /// # Errors
  ///
  /// Returns an error when the objects chunk or the graph header is missing or unreadable.
  pub fn read_objects_from_chunks<D: ChunkDataSource>(chunks: &[ChunkReader<D>]) -> XrfResult<SpawnPlacedObjects> {
    let levels: GraphVertexLevels = Self::read_vertex_levels_from_chunks(chunks)?;
    let mut objects: Vec<SpawnPlacedObject> = Vec::new();
    let mut skipped: Vec<SpawnSkippedObject> = Vec::new();
    let total: u32 = SpawnALifeSpawnsChunk::read_each(
      &mut ChunkReader::find_required_by_id(chunks, SpawnALifeSpawnsChunk::CHUNK_ID)?,
      |index, object| match object {
        Ok(object) => objects.push(SpawnPlacedObject {
          level: levels.get_object_level(&object).map(|level| level.id),
          object,
        }),
        Err(error) => skipped.push(SpawnSkippedObject {
          index,
          reason: error.to_string(),
        }),
      },
    )?;

    Ok(SpawnPlacedObjects {
      levels: levels.levels,
      objects,
      total,
      skipped,
    })
  }

  /// The alife objects a spawn file places on one level, by the level each one's game vertex stands on, reading nothing
  /// of the file but its objects and the head of its graph.
  ///
  /// # Errors
  ///
  /// Returns an error when the objects chunk or the head of the graph is missing or cannot be read.
  pub fn read_level_objects_from_chunks<D: ChunkDataSource>(
    chunks: &[ChunkReader<D>],
    level: &str,
  ) -> XrfResult<SpawnLevelObjects> {
    let levels: GraphVertexLevels = Self::read_vertex_levels_from_chunks(chunks)?;
    let mut objects: Vec<AlifeObject> = Vec::new();
    let mut arrivals: Vec<SpawnLevelArrival> = Vec::new();
    let mut skipped: Vec<SpawnSkippedObject> = Vec::new();
    let total: u32 = SpawnALifeSpawnsChunk::read_each(
      &mut ChunkReader::find_required_by_id(chunks, SpawnALifeSpawnsChunk::CHUNK_ID)?,
      |index, object| match object {
        Ok(object) => {
          if let AlifeObjectInherited::SeLevelChanger(changer) = &object.inherited {
            let destination: Option<&str> = levels.get_level(changer.dest_game_vertex_id).map(|it| it.name.as_str());

            arrivals.extend(SpawnLevelArrival::of(&object.header.name, changer, destination, level));
          }

          if levels
            .get_object_level(&object)
            .is_some_and(|it| it.name.eq_ignore_ascii_case(level))
          {
            objects.push(object);
          }
        }
        Err(error) => skipped.push(SpawnSkippedObject {
          index,
          reason: error.to_string(),
        }),
      },
    )?;

    Ok(SpawnLevelObjects {
      objects,
      arrivals,
      total,
      skipped,
    })
  }

  /// What a spawn file's graph and patrols hold of one level: the graph's levels, the level's game vertices, and the
  /// patrols whose first point's game vertex stands on it, reading nothing of the objects.
  ///
  /// # Errors
  ///
  /// Returns an error when the graph or patrols chunk is missing or cannot be read.
  pub fn read_level_graph_from_chunks<D: ChunkDataSource>(
    chunks: &[ChunkReader<D>],
    level: &str,
  ) -> XrfResult<SpawnLevelGraph> {
    let graph: GraphVertexLevels = Self::read_vertex_levels_from_chunks(chunks)?;
    let is_on_level = |game_vertex_id: u16| {
      graph
        .get_level(game_vertex_id)
        .is_some_and(|it| it.name.eq_ignore_ascii_case(level))
    };
    let points: Vec<SpawnLevelGraphPoint> = (0..=u16::MAX)
      .zip(&graph.vertices)
      .filter(|(id, _)| is_on_level(*id))
      .map(|(game_vertex_id, vertex)| SpawnLevelGraphPoint {
        game_vertex_id,
        level_point: vertex.level_point,
      })
      .collect();
    let patrols: Vec<Patrol> = ChunkReader::find_required_by_id(chunks, SpawnPatrolsChunk::CHUNK_ID)?
      .read_xr::<SpawnPatrolsChunk>()?
      .patrols
      .into_iter()
      .filter(|patrol| {
        patrol
          .points
          .first()
          .is_some_and(|point| is_on_level(point.game_vertex_id))
      })
      .collect();

    Ok(SpawnLevelGraph {
      levels: graph.levels,
      points,
      patrols,
    })
  }

  /// Write spawn file data to the file by provided path, making the directories above it: encoded whole first and
  /// staged beside it, so a failure leaves whatever was there before.
  pub fn write_to_path<P: AsRef<Path>>(&self, path: &P) -> XrfResult {
    let mut bytes: Vec<u8> = Vec::new();

    self.write_to(&mut bytes)?;

    Ok(StagedFile::write_creating_directories(path.as_ref(), &bytes)?)
  }

  /// Writes the spawn file to `writer`.
  ///
  /// # Errors
  ///
  /// Returns an error when the header's counts disagree with what the file holds, the engine would refuse or misread
  /// the file ([`Self::ensure_engine_agreement`]), or a chunk cannot be written.
  pub fn write_to(&self, writer: &mut dyn Write) -> XrfResult {
    self.ensure_header_counts()?;
    self.ensure_engine_agreement()?;

    let mut header_chunk_writer: ChunkWriter = ChunkWriter::new();
    header_chunk_writer.write_xr(&self.header)?;
    header_chunk_writer.flush_chunk_into(writer, SpawnHeaderChunk::CHUNK_ID)?;

    let mut alife_spawn_chunk_writer: ChunkWriter = ChunkWriter::new();
    alife_spawn_chunk_writer.write_xr(&self.alife_spawn)?;
    alife_spawn_chunk_writer.flush_chunk_into(writer, SpawnALifeSpawnsChunk::CHUNK_ID)?;

    let mut artefact_spawn_chunk_writer: ChunkWriter = ChunkWriter::new();
    artefact_spawn_chunk_writer.write_xr(&self.artefact_spawn)?;
    artefact_spawn_chunk_writer.flush_chunk_into(writer, SpawnArtefactSpawnsChunk::CHUNK_ID)?;

    let mut patrols_chunk_writer: ChunkWriter = ChunkWriter::new();
    patrols_chunk_writer.write_xr(&self.patrols)?;
    patrols_chunk_writer.flush_chunk_into(writer, SpawnPatrolsChunk::CHUNK_ID)?;

    let mut graphs_chunk_writer: ChunkWriter = ChunkWriter::new();
    graphs_chunk_writer.write_xr(&self.graphs)?;
    graphs_chunk_writer.flush_chunk_into(writer, SpawnGraphsChunk::CHUNK_ID)?;

    Ok(())
  }

  /// Imports the unpacked set on disk at `path`, as [`Self::import`] does one in memory.
  ///
  /// # Errors
  ///
  /// Returns an error when `path` is not a directory or a file in it cannot be read, or for what [`Self::import`]
  /// refuses.
  pub fn import_from_path<P: AsRef<Path>>(path: &P) -> XrfResult<Self> {
    Self::import(&UnpackedDirectory::read_from_path(path.as_ref(), |name| {
      Self::UNPACKED_FILE_NAMES.contains(&name)
    })?)
  }

  /// Exports the set into the directory on disk at `path`, creating it.
  ///
  /// # Errors
  ///
  /// Returns an error for what [`Self::export`] refuses, or when a file cannot be written.
  pub fn export_to_path<P: AsRef<Path>>(&self, path: &P) -> XrfResult {
    let mut directory: UnpackedDirectory = UnpackedDirectory::new(path.as_ref());

    self.export(&mut directory)?;

    directory.write_to_path(path.as_ref())
  }
}

impl DirectoryImportExport for SpawnFile {
  fn import(directory: &UnpackedDirectory) -> XrfResult<Self> {
    Ok(Self {
      header: SpawnHeaderChunk::import(directory)?,
      alife_spawn: SpawnALifeSpawnsChunk::import(directory)?,
      artefact_spawn: SpawnArtefactSpawnsChunk::import(directory)?,
      patrols: SpawnPatrolsChunk::import(directory)?,
      graphs: SpawnGraphsChunk::import(directory)?,
    })
  }

  fn export(&self, directory: &mut UnpackedDirectory) -> XrfResult {
    self.header.export(directory)?;
    self.alife_spawn.export(directory)?;
    self.artefact_spawn.export(directory)?;
    self.patrols.export(directory)?;
    self.graphs.export(directory)?;

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use std::fs;
  use std::path::PathBuf;

  use uuid::uuid;
  use xrf_chunk::{ChunkReadWrite, ChunkReader, ChunkWriter, InMemoryChunkDataSource};
  use xrf_error::XrfResult;
  use xrf_fs::StagingFaults;
  use xrf_math::Vector3d;
  use xrf_testing::{GeneratedResources, RefusedPublication};

  use super::SpawnFile;
  use crate::chunks::spawn_graphs_chunk::SpawnGraphsChunk;
  use crate::chunks::spawn_patrols_chunk::SpawnPatrolsChunk;
  use crate::data::alife::placed::spawn_placed_objects::SpawnPlacedObjects;
  use crate::data::graph::graph_header::GraphHeader;
  use crate::data::graph::graph_level::GraphLevel;
  use crate::data::graph::graph_vertex::GraphVertex;
  use crate::data::graph::level_view::spawn_level_graph::SpawnLevelGraph;
  use crate::data::graph::level_view::spawn_level_graph_point::SpawnLevelGraphPoint;
  use crate::data::patrols::patrol::Patrol;
  use crate::data::patrols::patrol_point::PatrolPoint;
  use crate::fixtures::EmptySpawnFile;

  fn new_level(id: u8, name: &str, offset: f32) -> GraphLevel {
    GraphLevel {
      id,
      name: String::from(name),
      section: String::from(name),
      guid: uuid!("78e55023-10b1-426f-9247-bb680e5fe0b7"),
      offset: Vector3d::new(offset, 0.0, 0.0),
    }
  }

  fn new_vertex(level_id: u8, x: f32) -> GraphVertex {
    GraphVertex {
      level_point: Vector3d::new(x, 1.0, -x),
      game_point: Vector3d::new(0.0, 0.0, 0.0),
      level_id,
      level_vertex_id: 0,
      vertex_type: (0, 0, 0, 0).into(),
      edges_offset: 0,
      level_points_offset: 0,
      edges_count: 0,
      level_points_count: 0,
    }
  }

  fn new_patrol(name: &str, game_vertex_id: u16) -> Patrol {
    Patrol {
      name: String::from(name),
      points: vec![PatrolPoint {
        name: String::from("wp00"),
        position: Vector3d::new(0.0, 0.0, 0.0),
        flags: 0,
        level_vertex_id: 0,
        game_vertex_id,
      }],
      links: vec![],
    }
  }

  #[test]
  fn keeps_the_previous_file_when_publication_fails() -> XrfResult {
    let path: PathBuf = GeneratedResources::create_dir("spawn_file/publication")?.join("all.spawn");
    let spawn: SpawnFile = EmptySpawnFile::build();

    fs::write(&path, b"previous")?;
    StagingFaults::fail_next_write();

    assert!(spawn.write_to_path(&path).is_err());
    RefusedPublication::assert_left_previous(&path, b"previous");

    Ok(())
  }

  // The engine sizes its registry by the header's count.
  #[test]
  fn refuses_to_write_a_header_that_miscounts_its_objects() {
    let mut spawn: SpawnFile = EmptySpawnFile::build();

    spawn.header.objects_count = 1;

    let mut bytes: Vec<u8> = Vec::new();
    let error: String = spawn
      .write_to(&mut bytes)
      .expect_err("a header counting an object the file lacks")
      .to_string();

    assert!(
      error.contains("Spawn file objects: expected 1 items, found 0"),
      "{error}"
    );
    assert!(bytes.is_empty());
  }

  #[test]
  fn reads_the_graph_points_and_patrols_of_one_level() -> XrfResult {
    let graphs: SpawnGraphsChunk = SpawnGraphsChunk {
      header: GraphHeader {
        version: 10,
        vertices_count: 3,
        edges_count: 0,
        points_count: 0,
        guid: uuid!("78e55023-10b1-426f-9247-bb680e5fe0b7"),
        levels_count: 2,
      },
      levels: vec![new_level(118, "pripyat", 900.0), new_level(108, "zaton", 0.0)],
      vertices: vec![new_vertex(108, 10.0), new_vertex(118, 20.0), new_vertex(108, 30.0)],
      edges: vec![],
      points: vec![],
      cross_tables: vec![],
    };
    let patrols: SpawnPatrolsChunk = SpawnPatrolsChunk {
      patrols: vec![new_patrol("zat_walk", 2), new_patrol("pri_walk", 1)],
    };
    let mut graphs_writer: ChunkWriter = ChunkWriter::new();
    let mut patrols_writer: ChunkWriter = ChunkWriter::new();

    graphs.write(&mut graphs_writer)?;
    patrols.write(&mut patrols_writer)?;

    let mut bytes: Vec<u8> = graphs_writer.flush_chunk_into_buffer(SpawnGraphsChunk::CHUNK_ID)?;

    patrols_writer.flush_chunk_into(&mut bytes, SpawnPatrolsChunk::CHUNK_ID)?;

    let chunks: Vec<ChunkReader<InMemoryChunkDataSource>> = ChunkReader::from_vec(bytes)?.read_children()?;
    let graph: SpawnLevelGraph = SpawnFile::read_level_graph_from_chunks(&chunks, "Zaton")?;

    assert_eq!(
      graph.points,
      vec![
        SpawnLevelGraphPoint {
          game_vertex_id: 0,
          level_point: Vector3d::new(10.0, 1.0, -10.0),
        },
        SpawnLevelGraphPoint {
          game_vertex_id: 2,
          level_point: Vector3d::new(30.0, 1.0, -30.0),
        },
      ]
    );
    assert_eq!(
      graph.patrols.iter().map(|it| it.name.as_str()).collect::<Vec<_>>(),
      vec!["zat_walk"]
    );
    assert_eq!(graph.get_level("PRIPYAT").map(|it| it.offset.x), Some(900.0));

    Ok(())
  }

  #[test]
  fn reads_every_object_of_a_spawn_with_the_graph_levels_naming_them() -> XrfResult {
    let spawn: SpawnFile = EmptySpawnFile::build();
    let mut bytes: Vec<u8> = Vec::new();

    spawn.write_to(&mut bytes)?;

    let chunks: Vec<ChunkReader<InMemoryChunkDataSource>> = ChunkReader::from_vec(bytes)?.read_children()?;
    let placed: SpawnPlacedObjects = SpawnFile::read_objects_from_chunks(&chunks)?;

    assert_eq!(placed.levels, spawn.graphs.levels);
    assert!(placed.objects.is_empty());
    assert_eq!(placed.total, 0);
    assert!(placed.skipped.is_empty());

    Ok(())
  }
}
