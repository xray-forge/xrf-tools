use std::fmt;

use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter};
use xrf_bytes::FormatWidth;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::UnpackedDirectory;
use xrf_ltx::{DirectoryImportExport, Ltx, LtxImportExport, LtxRecordReader, LtxRecordWriter};

use crate::data::graph::graph_cross_table::GraphCrossTable;
use crate::data::graph::graph_edge::GraphEdge;
use crate::data::graph::graph_header::GraphHeader;
use crate::data::graph::graph_level::GraphLevel;
use crate::data::graph::graph_level_point::GraphLevelPoint;
use crate::data::graph::graph_vertex::GraphVertex;

/// Byte span of a graph's edge or level point table, from the first vertex, and the size of one record.
struct GraphTable {
  start: u64,
  end: u64,
  record: u64,
}

impl GraphTable {
  /// Returns whether `count` records from `offset` start on a record boundary and end within the table.
  fn holds(&self, offset: u32, count: u8) -> bool {
    let start: u64 = u64::from(offset);

    start >= self.start
      && start + u64::from(count) * self.record <= self.end
      && (start - self.start).is_multiple_of(self.record)
  }

  /// Returns the offset `CGameGraph` stores for a vertex whose first record has index `records` in this table.
  fn get_offset(&self, records: u64, what: &str) -> XrfResult<u32> {
    let offset: u64 = self.start + records * self.record;

    u32::try_from(offset).map_err(|_| XrfError::invalid(format!("{what} {offset} exceeds the u32 format limit")))
  }
}

/// Game graph of a spawn set (`GameGraph::CHeader::load`, `GameGraph::SLevel::load`, `CGameGraph::Initialize`).
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpawnGraphsChunk {
  pub header: GraphHeader,
  pub levels: Vec<GraphLevel>,
  pub vertices: Vec<GraphVertex>,
  pub edges: Vec<GraphEdge>,
  pub points: Vec<GraphLevelPoint>,
  pub cross_tables: Vec<GraphCrossTable>,
}

impl SpawnGraphsChunk {
  pub const CHUNK_ID: u32 = 4;

  /// Largest node id a vertex can store, in 24 bits.
  pub const MAX_LEVEL_VERTEX_ID: u32 = (1 << 24) - 1;

  /// Sets the header's counts and each vertex's edge and level point offsets.
  ///
  /// Offsets are in bytes from the first vertex, and the records of a vertex follow those of the previous vertex.
  ///
  /// # Errors
  ///
  /// Returns an error when a count or an offset exceeds its field, or when the vertices do not count exactly the edges
  /// and level points held.
  pub fn derive_layout(&mut self) -> XrfResult {
    self.header.vertices_count = u32::narrow(self.vertices.len(), "Game graph vertices")?;
    self.header.edges_count = u32::narrow(self.edges.len(), "Game graph edges")?;
    self.header.points_count = u32::narrow(self.points.len(), "Game graph level points")?;
    self.header.levels_count = u8::narrow(self.levels.len(), "Game graph levels")?;

    let [edge_table, point_table] = self.get_tables();
    let (mut edges, mut points): (u64, u64) = (0, 0);

    for vertex in &mut self.vertices {
      vertex.edges_offset = edge_table.get_offset(edges, "Game graph edge offset")?;
      vertex.level_points_offset = point_table.get_offset(points, "Game graph level point offset")?;
      edges += u64::from(vertex.edges_count);
      points += u64::from(vertex.level_points_count);
    }

    if edges != self.edges.len() as u64 || points != self.points.len() as u64 {
      return Err(XrfError::invalid(format!(
        "The game graph's vertices count {edges} edges and {points} level points, but it holds {} and {}",
        self.edges.len(),
        self.points.len()
      )));
    }

    Ok(())
  }

  /// Checks that the engine can load the graph:
  ///
  /// - Every edge leads to a vertex of the graph.
  /// - Every vertex is on a listed level, has a 24-bit node id, and points at whole records of the edge and level point
  ///   tables.
  /// - Cross tables are one per level in ascending level id order (`CGameGraph::set_current_level`). Each names its
  ///   level and this graph, counts the level's vertices, and maps every cell to a vertex on that level.
  ///
  /// # Errors
  ///
  /// Returns an error naming the first mismatch.
  pub fn ensure_engine_layout(&self) -> XrfResult {
    let vertices: usize = self.vertices.len();
    let [edge_table, point_table] = self.get_tables();
    let invalid = |message: String| Err(XrfError::invalid(message));

    for (index, edge) in self.edges.iter().enumerate() {
      if edge.game_vertex_id.get_index() >= vertices {
        return invalid(format!(
          "Game graph edge {index} leads to vertex {} of {vertices}",
          edge.game_vertex_id
        ));
      }
    }

    for (index, vertex) in self.vertices.iter().enumerate() {
      if !self.levels.iter().any(|level| level.id == vertex.level_id) {
        return invalid(format!(
          "Game vertex {index} stands on level {}, which the graph lacks",
          vertex.level_id
        ));
      }

      if vertex.level_vertex_id > Self::MAX_LEVEL_VERTEX_ID {
        return invalid(format!(
          "Game vertex {index} names node {}, past 24 bits",
          vertex.level_vertex_id
        ));
      }

      if !edge_table.holds(vertex.edges_offset, vertex.edges_count) {
        return invalid(format!("Game vertex {index}'s edges lie off the edge table"));
      }

      if !point_table.holds(vertex.level_points_offset, vertex.level_points_count) {
        return invalid(format!(
          "Game vertex {index}'s level points lie off the level point table"
        ));
      }
    }

    if self.cross_tables.len() != self.levels.len() {
      return invalid(format!(
        "The game graph holds {} levels but {} cross tables",
        self.levels.len(),
        self.cross_tables.len()
      ));
    }

    for (level, table) in self.get_ranked_levels() {
      // The counts were checked above, so every level has a table.
      let Some(table) = table else {
        continue;
      };
      let level_vertices: u32 = self
        .vertices
        .iter()
        .filter(|vertex| vertex.level_id == level.id)
        .count() as u32;

      if table.level_guid != level.guid || table.game_guid != self.header.guid {
        return invalid(format!(
          "The cross table of level {} names level {} and graph {}, not {} and {}",
          level.name, table.level_guid, table.game_guid, level.guid, self.header.guid
        ));
      }

      if table.vertices_count != level_vertices {
        return invalid(format!(
          "The cross table of level {} counts {} vertices, the level holds {level_vertices}",
          level.name, table.vertices_count
        ));
      }

      if let Some((node, cell)) = table.cells.iter().enumerate().find(|(_, cell)| {
        self
          .vertices
          .get(cell.get_game_vertex_id().get_index())
          .is_none_or(|vertex| vertex.level_id != level.id)
      }) {
        return invalid(format!(
          "Node {node} of level {} belongs to game vertex {}, not one of the level's",
          level.name,
          cell.get_game_vertex_id()
        ));
      }
    }

    Ok(())
  }

  /// Returns the levels in ascending id order, each with its cross table as `CGameGraph::set_current_level` pairs them;
  /// `None` when the graph holds fewer tables than levels.
  pub fn get_ranked_levels(&self) -> Vec<(&GraphLevel, Option<&GraphCrossTable>)> {
    let mut levels: Vec<&GraphLevel> = self.levels.iter().collect();

    levels.sort_by_key(|level| level.id);

    levels
      .into_iter()
      .enumerate()
      .map(|(rank, level)| (level, self.cross_tables.get(rank)))
      .collect()
  }

  /// Returns the edges leaving `vertex` by its edge offset (`CGameGraph::begin`); `None` when the offset is outside the
  /// edge table.
  pub fn get_edges(&self, vertex: &GraphVertex) -> Option<&[GraphEdge]> {
    let [edge_table, _] = self.get_tables();

    if !edge_table.holds(vertex.edges_offset, vertex.edges_count) {
      return None;
    }

    let first: usize = usize::try_from((u64::from(vertex.edges_offset) - edge_table.start) / edge_table.record).ok()?;

    self.edges.get(first..first + usize::from(vertex.edges_count))
  }

  /// Returns the edge and level point tables, which follow the vertices.
  fn get_tables(&self) -> [GraphTable; 2] {
    let edges: u64 = self.vertices.len() as u64 * GraphVertex::MIN_SERIALIZED_SIZE;
    let points: u64 = edges + self.edges.len() as u64 * GraphEdge::MIN_SERIALIZED_SIZE;

    [
      GraphTable {
        start: edges,
        end: points,
        record: GraphEdge::MIN_SERIALIZED_SIZE,
      },
      GraphTable {
        start: points,
        end: points + self.points.len() as u64 * GraphLevelPoint::MIN_SERIALIZED_SIZE,
        record: GraphLevelPoint::MIN_SERIALIZED_SIZE,
      },
    ]
  }

  /// Checks that the header's counts match the graph, since `CGameGraph` locates each table by the counts before it.
  fn ensure_header_counts(&self) -> XrfResult {
    XrfError::ensure_length(&self.levels, self.header.levels_count as usize, "Graph levels")?;
    XrfError::ensure_length(&self.vertices, self.header.vertices_count as usize, "Graph vertices")?;
    XrfError::ensure_length(&self.edges, self.header.edges_count as usize, "Graph edges")?;
    XrfError::ensure_length(&self.points, self.header.points_count as usize, "Graph points")
  }
}

impl ChunkReadWrite for SpawnGraphsChunk {
  /// Reads the graphs chunk.
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    log::debug!("Reading graphs chunk, bytes {}", reader.read_bytes_remain());

    let header: GraphHeader = reader.read_xr()?;

    let mut levels: Vec<GraphLevel> = reader.reserve_declared(
      header.levels_count.into(),
      GraphLevel::MIN_SERIALIZED_SIZE,
      "graph levels",
    )?;

    for _ in 0..header.levels_count {
      levels.push(reader.read_xr()?);
    }

    let mut vertices: Vec<GraphVertex> = reader.reserve_declared(
      header.vertices_count.into(),
      GraphVertex::MIN_SERIALIZED_SIZE,
      "graph vertices",
    )?;

    for _ in 0..header.vertices_count {
      vertices.push(reader.read_xr()?);
    }

    let mut edges: Vec<GraphEdge> =
      reader.reserve_declared(header.edges_count.into(), GraphEdge::MIN_SERIALIZED_SIZE, "graph edges")?;

    for _ in 0..header.edges_count {
      edges.push(reader.read_xr()?);
    }

    let mut points: Vec<GraphLevelPoint> = reader.reserve_declared(
      header.points_count.into(),
      GraphLevelPoint::MIN_SERIALIZED_SIZE,
      "graph level points",
    )?;

    for _ in 0..header.points_count {
      points.push(reader.read_xr()?);
    }

    let cross_tables: Vec<GraphCrossTable> = reader.read_xr_list()?;

    log::debug!("Read graphs ver {}, {} bytes", header.version, reader.read_bytes_len(),);

    let graphs: Self = Self {
      header,
      levels,
      vertices,
      edges,
      points,
      cross_tables,
    };

    graphs.ensure_header_counts()?;
    reader.ensure_read("Expect graphs chunk to be ended")?;

    Ok(graphs)
  }

  /// Writes the graphs chunk.
  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    self.ensure_header_counts()?;
    self.header.write(writer)?;

    for level in &self.levels {
      writer.write_xr(level)?;
    }

    for vertex in &self.vertices {
      writer.write_xr(vertex)?;
    }

    for edge in &self.edges {
      writer.write_xr(edge)?;
    }

    for point in &self.points {
      writer.write_xr(point)?;
    }

    writer.write_xr_list(&self.cross_tables)?;

    log::debug!("Written graphs chunk, {} bytes", writer.bytes_written());

    Ok(())
  }
}

impl DirectoryImportExport for SpawnGraphsChunk {
  /// Imports the graphs from the unpacked directory.
  fn import(directory: &UnpackedDirectory) -> XrfResult<Self> {
    let header: GraphHeader = GraphHeader::import("header", &Ltx::read_from_unpacked(directory, "graphs_header.ltx")?)?;

    let levels: Vec<GraphLevel> =
      LtxRecordReader::import_indexed(directory, "graphs_levels.ltx", header.levels_count as usize)?;
    let vertices: Vec<GraphVertex> =
      LtxRecordReader::import_indexed(directory, "graphs_vertices.ltx", header.vertices_count as usize)?;
    let points: Vec<GraphLevelPoint> =
      LtxRecordReader::import_indexed(directory, "graphs_points.ltx", header.points_count as usize)?;
    let edges: Vec<GraphEdge> =
      LtxRecordReader::import_indexed(directory, "graphs_edges.ltx", header.edges_count as usize)?;

    let cross_tables: Vec<GraphCrossTable> = GraphCrossTable::import_list(directory.read("graphs_cross_tables.gct")?)?;

    log::debug!("Imported graphs chunk");

    Ok(Self {
      header,
      levels,
      vertices,
      edges,
      points,
      cross_tables,
    })
  }

  /// Exports the graphs into the unpacked directory, one file per part of the graph.
  fn export(&self, directory: &mut UnpackedDirectory) -> XrfResult {
    let mut graphs_header_ltx: LtxRecordWriter = LtxRecordWriter::new();

    self.header.export("header", &mut graphs_header_ltx)?;

    directory.insert("graphs_header.ltx", graphs_header_ltx.into_bytes()?);

    let mut graphs_level_ltx: LtxRecordWriter = LtxRecordWriter::new();

    for (index, level) in self.levels.iter().enumerate() {
      level.export(&index.to_string(), &mut graphs_level_ltx)?;
    }

    directory.insert("graphs_levels.ltx", graphs_level_ltx.into_bytes()?);

    log::debug!("Exported graph levels");

    let mut graphs_vertices_ltx: LtxRecordWriter = LtxRecordWriter::new();

    for (index, vertex) in self.vertices.iter().enumerate() {
      vertex.export(&index.to_string(), &mut graphs_vertices_ltx)?;
    }

    directory.insert("graphs_vertices.ltx", graphs_vertices_ltx.into_bytes()?);

    log::debug!("Exported graph vertices");

    let mut graphs_points_ltx: LtxRecordWriter = LtxRecordWriter::new();

    for (index, point) in self.points.iter().enumerate() {
      point.export(&index.to_string(), &mut graphs_points_ltx)?;
    }

    directory.insert("graphs_points.ltx", graphs_points_ltx.into_bytes()?);

    log::debug!("Exported graph points");

    let mut graphs_edges_ltx: LtxRecordWriter = LtxRecordWriter::new();

    for (index, edge) in self.edges.iter().enumerate() {
      edge.export(&index.to_string(), &mut graphs_edges_ltx)?;
    }

    directory.insert("graphs_edges.ltx", graphs_edges_ltx.into_bytes()?);

    log::debug!("Exported graph edges");

    let mut cross_tables: Vec<u8> = Vec::new();

    GraphCrossTable::export_list(&self.cross_tables, &mut cross_tables)?;
    directory.insert("graphs_cross_tables.gct", cross_tables);

    log::debug!("Exported graph cross tables");

    log::debug!("Exported graphs chunk");

    Ok(())
  }
}

impl fmt::Debug for SpawnGraphsChunk {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(
      formatter,
      "GraphsChunk {{ header: {:?}, levels: Vector[{}], vertices: Vector[{}] }}",
      self.header,
      self.levels.len(),
      self.vertices.len(),
    )
  }
}

#[cfg(test)]
mod tests {
  use uuid::uuid;
  use xray_chunk::{ChunkReadWrite, ChunkReader, ChunkWriter, InMemoryChunkDataSource};
  use xrf_error::XrfResult;
  use xrf_math::Vector3d;
  use xrf_testing::{FileSlice, GeneratedResources};

  use crate::chunks::spawn_graphs_chunk::SpawnGraphsChunk;
  use crate::data::graph::game_vertex_id::GameVertexId;
  use crate::data::graph::graph_cross_table::GraphCrossTable;
  use crate::data::graph::graph_cross_table_cell::GraphCrossTableCell;
  use crate::data::graph::graph_edge::GraphEdge;
  use crate::data::graph::graph_header::GraphHeader;
  use crate::data::graph::graph_level::GraphLevel;
  use crate::data::graph::graph_level_point::GraphLevelPoint;
  use crate::data::graph::graph_vertex::GraphVertex;

  #[test]
  fn test_read_write_empty() -> XrfResult {
    let filename: String = String::from("read_write_empty.chunk");

    let original: SpawnGraphsChunk = SpawnGraphsChunk {
      header: GraphHeader {
        version: 10,
        vertices_count: 0,
        edges_count: 0,
        points_count: 0,
        guid: uuid!("78e55023-10b1-426f-9247-bb680e5fe0b7"),
        levels_count: 0,
      },
      levels: vec![],
      vertices: vec![],
      edges: vec![],
      points: vec![],
      cross_tables: vec![],
    };

    let mut writer: ChunkWriter = ChunkWriter::new();

    original.write(&mut writer)?;

    assert_eq!(writer.bytes_written(), 28);

    let bytes_written: usize = writer.flush_chunk_into(
      &mut GeneratedResources::overwrite(&GeneratedResources::sample_name(file!(), &filename))?,
      0,
    )?;

    assert_eq!(bytes_written, 28);

    let file: FileSlice = GeneratedResources::open_slice(&GeneratedResources::sample_name(file!(), &filename))?;

    assert_eq!(file.bytes_remaining(), 28 + 8);

    let mut reader: ChunkReader = ChunkReader::from_slice(file)?
      .read_child_by_index(0)
      .expect("0 index chunk to exist");

    assert_eq!(SpawnGraphsChunk::read(&mut reader)?, original);

    Ok(())
  }

  #[test]
  fn test_read_write() -> XrfResult {
    let filename: String = String::from("read_write.chunk");

    let original: SpawnGraphsChunk = SpawnGraphsChunk {
      header: GraphHeader {
        version: 12,
        vertices_count: 2,
        edges_count: 4,
        points_count: 3,
        guid: uuid!("78e55023-10b1-426f-9247-bb680e5fe0b7"),
        levels_count: 2,
      },
      levels: vec![
        GraphLevel {
          id: 25,
          name: String::from("test-level-1"),
          section: String::from("test-level-section-1"),
          guid: uuid!("78e55023-10b1-426f-9247-bb680e5fe0b7"),
          offset: Vector3d::new(2.5, 4.55, -6.5),
        },
        GraphLevel {
          id: 26,
          name: String::from("test-level"),
          section: String::from("test-level-section"),
          guid: uuid!("89e55023-10b1-426f-9247-bb680e5fe0c8"),
          offset: Vector3d::new(3.5, 5.55, -7.5),
        },
      ],
      vertices: vec![
        GraphVertex {
          level_point: Vector3d::new(12.5, 11.6, 12.3),
          game_point: Vector3d::new(1.5, -4.0, 1000.0),
          level_id: 255,
          level_vertex_id: 4000,
          vertex_type: (1, 2, 3, 4).into(),
          edges_offset: 540,
          level_points_offset: 4000,
          edges_count: 252,
          level_points_count: 253,
        },
        GraphVertex {
          level_point: Vector3d::new(43.5, 15.6, 0.3),
          game_point: Vector3d::new(0.5, -4.0, 44.0),
          level_id: 255,
          level_vertex_id: 3000,
          vertex_type: (4, 2, 4, 4).into(),
          edges_offset: 31,
          level_points_offset: 623,
          edges_count: 252,
          level_points_count: 23,
        },
      ],
      edges: vec![
        GraphEdge {
          game_vertex_id: GameVertexId(713),
          distance: 21.50,
        },
        GraphEdge {
          game_vertex_id: GameVertexId(714),
          distance: 8443.50,
        },
        GraphEdge {
          game_vertex_id: GameVertexId(715),
          distance: 4.50,
        },
        GraphEdge {
          game_vertex_id: GameVertexId(716),
          distance: 3.0,
        },
      ],
      points: vec![
        GraphLevelPoint {
          position: Vector3d::new(1.5, 11.6, 12.7),
          distance: 100.50,
          level_vertex_id: 8000,
        },
        GraphLevelPoint {
          position: Vector3d::new(2.5, 11.6, 12.7),
          distance: 200.50,
          level_vertex_id: 8001,
        },
        GraphLevelPoint {
          position: Vector3d::new(3.5, 11.6, 12.7),
          distance: 300.50,
          level_vertex_id: 8002,
        },
      ],
      cross_tables: vec![
        GraphCrossTable {
          version: 16,
          nodes_count: 2,
          vertices_count: 4000,
          level_guid: uuid!("78e55023-10b1-426f-9247-bb680e5fe0b7"),
          game_guid: uuid!("78e55023-10b1-426f-9247-bb680e5fe0b8"),
          cells: vec![
            GraphCrossTableCell::new(GameVertexId(0), 1.4).expect("a stored vertex id"),
            GraphCrossTableCell::new(GameVertexId(1), 0.0).expect("a stored vertex id"),
          ],
        },
        GraphCrossTable {
          version: 16,
          nodes_count: 1,
          vertices_count: 3000,
          level_guid: uuid!("78e55023-10b1-426f-9247-bb680e5fe0b7"),
          game_guid: uuid!("78e55023-10b1-426f-9247-bb680e5fe0b8"),
          cells: vec![GraphCrossTableCell::new(GameVertexId(1), 2.1).expect("a stored vertex id")],
        },
      ],
    };

    let mut writer: ChunkWriter = ChunkWriter::new();

    original.write(&mut writer)?;

    assert_eq!(writer.bytes_written(), 432);

    let bytes_written: usize = writer.flush_chunk_into(
      &mut GeneratedResources::overwrite(&GeneratedResources::sample_name(file!(), &filename))?,
      0,
    )?;

    assert_eq!(bytes_written, 432);

    let file: FileSlice = GeneratedResources::open_slice(&GeneratedResources::sample_name(file!(), &filename))?;

    assert_eq!(file.bytes_remaining(), 432 + 8);

    let mut reader: ChunkReader = ChunkReader::from_slice(file)?
      .read_child_by_index(0)
      .expect("0 index chunk to exist");

    assert_eq!(SpawnGraphsChunk::read(&mut reader)?, original);

    Ok(())
  }

  fn mock_graphs_header(vertices_count: u16, edges_count: u32, points_count: u32, levels_count: u8) -> Vec<u8> {
    let mut bytes: Vec<u8> = vec![10];

    bytes.extend(vertices_count.to_le_bytes());
    bytes.extend(edges_count.to_le_bytes());
    bytes.extend(points_count.to_le_bytes());
    bytes.extend([0; 16]);
    bytes.push(levels_count);

    bytes
  }

  fn read_graphs_error(bytes: &[u8]) -> XrfResult<String> {
    let mut reader: ChunkReader<InMemoryChunkDataSource> = ChunkReader::from_bytes(bytes)?;

    Ok(
      SpawnGraphsChunk::read(&mut reader)
        .expect_err("expect the declared count to exceed the chunk")
        .to_string(),
    )
  }

  #[test]
  fn rejects_level_count_larger_than_the_chunk_before_reserving_it() -> XrfResult {
    let error: String = read_graphs_error(&mock_graphs_header(0, 0, 0, 255))?;

    assert!(
      error.contains("graph levels declares 255 entries"),
      "Unexpected error: {error}"
    );

    Ok(())
  }

  #[test]
  fn rejects_vertex_count_larger_than_the_chunk_before_reserving_it() -> XrfResult {
    let error: String = read_graphs_error(&mock_graphs_header(65535, 0, 0, 0))?;

    assert!(
      error.contains("graph vertices declares 65535 entries"),
      "Unexpected error: {error}"
    );

    Ok(())
  }

  #[test]
  fn rejects_edge_count_larger_than_the_chunk_before_reserving_it() -> XrfResult {
    let error: String = read_graphs_error(&mock_graphs_header(0, u32::MAX, 0, 0))?;

    assert!(
      error.contains("graph edges declares 4294967295 entries"),
      "Unexpected error: {error}"
    );

    Ok(())
  }

  #[test]
  fn rejects_level_point_count_larger_than_the_chunk_before_reserving_it() -> XrfResult {
    let error: String = read_graphs_error(&mock_graphs_header(0, 0, u32::MAX, 0))?;

    assert!(
      error.contains("graph level points declares 4294967295 entries"),
      "Unexpected error: {error}"
    );

    Ok(())
  }

  // Levels are listed out of id order; cross tables follow ascending ids.
  fn laid_out_graph() -> SpawnGraphsChunk {
    let guid = uuid!("11111111-1111-1111-1111-111111111111");
    let level = |id: u8, name: &str, guid| GraphLevel {
      id,
      name: String::from(name),
      section: format!("level{id}"),
      guid,
      offset: Vector3d::new(0.0, 0.0, 0.0),
    };
    let vertex = |level_id: u8, edges_count: u8| GraphVertex {
      level_point: Vector3d::new(0.0, 0.0, 0.0),
      game_point: Vector3d::new(0.0, 0.0, 0.0),
      level_id,
      level_vertex_id: 0,
      vertex_type: (0, 0, 0, 0).into(),
      edges_offset: 0,
      level_points_offset: 0,
      edges_count,
      level_points_count: 1,
    };
    let point = GraphLevelPoint {
      position: Vector3d::new(0.0, 0.0, 0.0),
      level_vertex_id: 0,
      distance: 0.0,
    };
    let table = |level_guid, vertices_count: u32, game_vertex_id: GameVertexId| GraphCrossTable {
      version: 10,
      nodes_count: 1,
      vertices_count,
      level_guid,
      game_guid: guid,
      cells: vec![GraphCrossTableCell::new(game_vertex_id, 0.0).expect("a stored vertex id")],
    };
    let (far, near) = (
      uuid!("22222222-2222-2222-2222-222222222222"),
      uuid!("33333333-3333-3333-3333-333333333333"),
    );
    let mut graph: SpawnGraphsChunk = SpawnGraphsChunk {
      header: GraphHeader {
        version: 10,
        vertices_count: 0,
        edges_count: 0,
        points_count: 0,
        guid,
        levels_count: 0,
      },
      levels: vec![level(20, "far", far), level(10, "near", near)],
      vertices: vec![vertex(20, 1), vertex(20, 1), vertex(10, 0)],
      edges: vec![
        GraphEdge {
          game_vertex_id: GameVertexId(1),
          distance: 5.0,
        },
        GraphEdge {
          game_vertex_id: GameVertexId(0),
          distance: 5.0,
        },
      ],
      points: vec![point.clone(), point.clone(), point],
      cross_tables: vec![table(near, 1, GameVertexId(2)), table(far, 2, GameVertexId(1))],
    };

    graph.derive_layout().expect("the graph lays out");
    graph
  }

  #[test]
  fn derives_counts_and_offsets_from_what_the_graph_holds() -> XrfResult {
    let graph: SpawnGraphsChunk = laid_out_graph();
    let offsets: Vec<(u32, u32)> = graph
      .vertices
      .iter()
      .map(|vertex| (vertex.edges_offset, vertex.level_points_offset))
      .collect();

    assert_eq!(
      (
        graph.header.vertices_count,
        graph.header.edges_count,
        graph.header.points_count,
        graph.header.levels_count
      ),
      (3, 2, 3, 2)
    );
    // Three vertices of 42 bytes, then two edges of 6, then the level points of 20.
    assert_eq!(offsets, vec![(126, 138), (132, 158), (138, 178)]);

    graph.ensure_engine_layout()?;

    let mut writer: ChunkWriter = ChunkWriter::new();

    graph.write(&mut writer)?;

    assert_eq!(
      SpawnGraphsChunk::read(&mut ChunkReader::from_bytes(&writer.buffer)?)?,
      graph
    );

    Ok(())
  }

  #[test]
  fn finds_a_vertexs_edges_by_its_offset() {
    let mut graph: SpawnGraphsChunk = laid_out_graph();
    let edges = |graph: &SpawnGraphsChunk, index: usize| {
      graph
        .get_edges(&graph.vertices[index])
        .map(|edges| edges.iter().map(|edge| edge.game_vertex_id.0).collect::<Vec<u32>>())
    };

    assert_eq!(edges(&graph, 0), Some(vec![1]));
    assert_eq!(edges(&graph, 1), Some(vec![0]));
    assert_eq!(edges(&graph, 2), Some(vec![]));

    graph.vertices[0].edges_offset = 7;

    assert_eq!(edges(&graph, 0), None);
  }

  #[test]
  fn refuses_counts_the_vertices_do_not_add_up_to() {
    let mut graph: SpawnGraphsChunk = laid_out_graph();

    graph.edges.pop();

    let error: String = graph.derive_layout().expect_err("expect a missing edge").to_string();

    assert!(error.contains("count 2 edges"), "Unexpected error: {error}");
  }

  fn assert_refused(change: impl FnOnce(&mut SpawnGraphsChunk), expected: &str) {
    let mut graph: SpawnGraphsChunk = laid_out_graph();

    change(&mut graph);

    let error: String = graph
      .ensure_engine_layout()
      .expect_err("expect the engine's layout refused")
      .to_string();

    assert!(error.contains(expected), "Expected {expected:?}, got: {error}");
  }

  #[test]
  fn refuses_what_the_engine_would_misread() {
    assert_refused(
      |graph| graph.edges[0].game_vertex_id = GameVertexId(3),
      "leads to vertex 3 of 3",
    );
    assert_refused(
      |graph| graph.vertices[2].level_id = 30,
      "level 30, which the graph lacks",
    );
    assert_refused(|graph| graph.vertices[0].level_vertex_id = 1 << 24, "past 24 bits");
    assert_refused(
      |graph| graph.vertices[1].edges_offset = 0,
      "edges lie off the edge table",
    );
    // Within the table, but between two edges.
    assert_refused(
      |graph| graph.vertices[0].edges_offset += 1,
      "edges lie off the edge table",
    );
    assert_refused(
      |graph| graph.vertices[2].level_points_offset += 20,
      "level points lie off the level point table",
    );
    assert_refused(
      |graph| {
        graph.cross_tables.pop();
      },
      "2 levels but 1 cross tables",
    );
    assert_refused(
      |graph| graph.cross_tables.swap(0, 1),
      "The cross table of level near names level",
    );
    assert_refused(
      |graph| {
        graph.cross_tables[1].cells[0] = GraphCrossTableCell::new(GameVertexId(2), 0.0).expect("a stored vertex id");
      },
      "belongs to game vertex 2",
    );
  }
}
