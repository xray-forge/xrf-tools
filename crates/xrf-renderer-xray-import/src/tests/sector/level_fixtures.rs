//! Synthetic compiled levels built in code.

use std::sync::Arc;

use xray_level::{
  LevelFile, LevelGeomFile, LevelGeomSource, LevelGeomVertexElement, LevelSectorComposition, LevelShadersChunk,
  LevelVisualsChunk,
};
use xray_ogf::{
  OgfChildrenLinkChunk, OgfGeometryContainerChunk, OgfHeaderChunk, OgfSwiContainerChunk, OgfSwiDataChunk,
  OgfTreeDefinitionChunk,
};

use crate::sector::imported_sector::ImportedSector;
use crate::sector::xray_sector_import::XraySectorImport;

/// Slide window as the engine stores it: first index, triangle count, vertex count.
pub(crate) type Window = (u32, u16, u16);

/// Creates a chunk: identifier, length, payload.
pub(crate) fn new_chunk(id: u32, payload: &[u8]) -> Vec<u8> {
  let mut bytes: Vec<u8> = id.to_le_bytes().to_vec();

  bytes.extend_from_slice(&(payload.len() as u32).to_le_bytes());
  bytes.extend_from_slice(payload);

  bytes
}

/// Creates a declaration element: stream, offset, type, method, usage, usage index.
fn new_element(offset: u16, kind: u8, usage: u8, usage_index: u8) -> Vec<u8> {
  let mut bytes: Vec<u8> = 0u16.to_le_bytes().to_vec();

  bytes.extend_from_slice(&offset.to_le_bytes());
  bytes.extend_from_slice(&[kind, 0, usage, usage_index]);

  bytes
}

/// Creates `D3DDECL_END`, which ends a declaration.
fn new_terminator() -> Vec<u8> {
  let mut bytes: Vec<u8> = LevelGeomVertexElement::TERMINATOR_STREAM.to_le_bytes().to_vec();

  bytes.extend_from_slice(&0u16.to_le_bytes());
  bytes.extend_from_slice(&[17, 0, 0, 0]);

  bytes
}

/// Creates `r1_decl_lmap`, xrLC's declaration of a lightmapped surface.
pub(crate) fn new_lightmapped_declaration() -> Vec<u8> {
  let mut bytes: Vec<u8> = new_element(0, 2, 0, 0);

  bytes.extend(new_element(12, 4, 3, 0));
  bytes.extend(new_element(16, 4, 6, 0));
  bytes.extend(new_element(20, 4, 7, 0));
  bytes.extend(new_element(24, 6, 5, 0));
  bytes.extend(new_element(28, 6, 5, 1));
  bytes.extend(new_terminator());

  bytes
}

/// Creates a declaration with only a position, as a fast path stores.
pub(crate) fn new_positions_declaration() -> Vec<u8> {
  let mut bytes: Vec<u8> = new_element(0, 2, 0, 0);

  bytes.extend(new_terminator());

  bytes
}

/// Creates a lightmapped vertex whose fields all decode to different values.
pub(crate) fn new_lightmapped_vertex(x: f32, y: f32, z: f32) -> Vec<u8> {
  let mut bytes: Vec<u8> = x.to_le_bytes().to_vec();

  bytes.extend_from_slice(&y.to_le_bytes());
  bytes.extend_from_slice(&z.to_le_bytes());
  // Normal, tangent and binormal, each in blue, green, red, alpha order.
  bytes.extend_from_slice(&[0, 128, 255, 77]);
  bytes.extend_from_slice(&[0, 128, 255, 0]);
  bytes.extend_from_slice(&[255, 128, 0, 0]);
  // One whole texture tile, then half a lightmap.
  bytes.extend_from_slice(&1024i16.to_le_bytes());
  bytes.extend_from_slice(&512i16.to_le_bytes());
  bytes.extend_from_slice(&16384i16.to_le_bytes());
  bytes.extend_from_slice(&(-16384i16).to_le_bytes());

  bytes
}

/// Creates a vertex of the positions-only declaration.
pub(crate) fn new_position_vertex(x: f32, y: f32, z: f32) -> Vec<u8> {
  let mut bytes: Vec<u8> = x.to_le_bytes().to_vec();

  bytes.extend_from_slice(&y.to_le_bytes());
  bytes.extend_from_slice(&z.to_le_bytes());

  bytes
}

/// Vertex buffer of a level: its declaration and its vertices.
pub(crate) struct GeomBuffer {
  pub declaration: Vec<u8>,
  pub vertices: Vec<Vec<u8>>,
}

/// Creates a `level.geom` of the given vertex buffers and one index buffer.
pub(crate) fn new_geometry_fixture(buffers: &[GeomBuffer], indices: &[u16]) -> Vec<u8> {
  let mut vertex_chunk: Vec<u8> = (buffers.len() as u32).to_le_bytes().to_vec();

  for buffer in buffers {
    vertex_chunk.extend_from_slice(&buffer.declaration);
    vertex_chunk.extend_from_slice(&(buffer.vertices.len() as u32).to_le_bytes());

    for vertex in &buffer.vertices {
      vertex_chunk.extend_from_slice(vertex);
    }
  }

  let mut index_chunk: Vec<u8> = 1u32.to_le_bytes().to_vec();

  index_chunk.extend_from_slice(&(indices.len() as u32).to_le_bytes());

  for index in indices {
    index_chunk.extend_from_slice(&index.to_le_bytes());
  }

  let mut bytes: Vec<u8> = new_chunk(LevelGeomFile::VERTEX_BUFFERS_CHUNK_ID, &vertex_chunk);

  bytes.extend(new_chunk(LevelGeomFile::INDEX_BUFFERS_CHUNK_ID, &index_chunk));

  bytes
}

/// Creates the `fsL_SWIS` chunk of a `level.geom`: one window table per entry, finest first.
pub(crate) fn new_slide_windows(tables: &[&[Window]]) -> Vec<u8> {
  let mut body: Vec<u8> = (tables.len() as u32).to_le_bytes().to_vec();

  for table in tables {
    body.extend_from_slice(&[0u8; 16]);
    body.extend_from_slice(&(table.len() as u32).to_le_bytes());
    body.extend(new_windows(table));
  }

  new_chunk(LevelGeomFile::SLIDE_WINDOWS_CHUNK_ID, &body)
}

/// Encodes windows as a table stores them, eight bytes each.
fn new_windows(windows: &[Window]) -> Vec<u8> {
  let mut bytes: Vec<u8> = Vec::new();

  for (offset, triangles, vertices) in windows {
    bytes.extend_from_slice(&offset.to_le_bytes());
    bytes.extend_from_slice(&triangles.to_le_bytes());
    bytes.extend_from_slice(&vertices.to_le_bytes());
  }

  bytes
}

/// Creates a progressive tree, `MT_TREE_PM`, that draws the windows of the level's table `table`.
pub(crate) fn new_progressive_tree(shader_id: u16, vertex_count: u32, index_count: u32, table: u32) -> Vec<u8> {
  let mut bytes: Vec<u8> = new_progressive_tree_without_table(shader_id, vertex_count, index_count);

  bytes.extend(new_chunk(OgfSwiContainerChunk::CHUNK_ID, &table.to_le_bytes()));

  bytes
}

/// Creates a progressive tree that names no table, which `FTreeVisual_PM::Load` asserts against.
pub(crate) fn new_progressive_tree_without_table(shader_id: u16, vertex_count: u32, index_count: u32) -> Vec<u8> {
  new_placed(
    // `MT_TREE_PM`.
    11,
    shader_id,
    0,
    vertex_count,
    index_count,
    0.0,
    [0.0, 0.0],
  )
}

/// Creates a progressive static, `MT_PROGRESSIVE`: a baked visual with its own windows.
pub(crate) fn new_progressive_drawable(
  shader_id: u16,
  vertex_count: u32,
  index_count: u32,
  windows: &[Window],
) -> Vec<u8> {
  new_progressive_drawable_from(shader_id, vertex_count, 0, index_count, windows)
}

/// Creates a progressive static whose indices start at `index_base` of the shared buffer.
pub(crate) fn new_progressive_drawable_from(
  shader_id: u16,
  vertex_count: u32,
  index_base: u32,
  index_count: u32,
  windows: &[Window],
) -> Vec<u8> {
  let mut bytes: Vec<u8> = new_visual(
    // `MT_PROGRESSIVE`.
    2,
    shader_id,
    0,
    0,
    vertex_count,
    index_base,
    index_count,
  );
  let mut data: Vec<u8> = vec![0u8; 16];

  data.extend_from_slice(&(windows.len() as u32).to_le_bytes());
  data.extend(new_windows(windows));
  bytes.extend(new_chunk(OgfSwiDataChunk::CHUNK_ID, &data));

  bytes
}

/// Opens render geometry from bytes in memory.
pub(crate) fn new_open_geometry(bytes: Vec<u8>) -> LevelGeomSource<xray_chunk::InMemoryChunkDataSource> {
  LevelGeomSource::open_from_bytes(bytes).expect("readable render geometry")
}

/// Creates an OGF header of the given model type and shader entry.
fn new_header(model_type: u8, shader_id: u16) -> Vec<u8> {
  new_header_at(model_type, shader_id, [0.0, 0.0, 0.0], [1.0, 1.0, 1.0])
}

/// Creates an OGF header that declares the given bounding box.
fn new_header_at(model_type: u8, shader_id: u16, min: [f32; 3], max: [f32; 3]) -> Vec<u8> {
  let mut bytes: Vec<u8> = vec![4, model_type];

  bytes.extend_from_slice(&shader_id.to_le_bytes());

  for value in [min[0], min[1], min[2], max[0], max[1], max[2], 0.0, 0.0, 0.0, 1.0] {
    bytes.extend_from_slice(&value.to_le_bytes());
  }

  new_chunk(OgfHeaderChunk::CHUNK_ID, &bytes)
}

/// Creates a visual that draws a range of the level's shared buffers.
pub(crate) fn new_drawable(
  shader_id: u16,
  vertex_base: u32,
  vertex_count: u32,
  index_base: u32,
  index_count: u32,
) -> Vec<u8> {
  new_drawable_of_buffer(shader_id, 0, vertex_base, vertex_count, index_base, index_count)
}

/// Creates a visual that draws a range of the given vertex buffer.
pub(crate) fn new_drawable_of_buffer(
  shader_id: u16,
  vertex_buffer: u32,
  vertex_base: u32,
  vertex_count: u32,
  index_base: u32,
  index_count: u32,
) -> Vec<u8> {
  new_visual(
    // `MT_NORMAL`.
    0,
    shader_id,
    vertex_buffer,
    vertex_base,
    vertex_count,
    index_base,
    index_count,
  )
}

/// Creates a visual of the given model type that draws a range of the shared buffers.
fn new_visual(
  model_type: u8,
  shader_id: u16,
  vertex_buffer: u32,
  vertex_base: u32,
  vertex_count: u32,
  index_base: u32,
  index_count: u32,
) -> Vec<u8> {
  let mut bytes: Vec<u8> = new_header(model_type, shader_id);
  let mut container: Vec<u8> = Vec::new();

  for value in [vertex_buffer, vertex_base, vertex_count, 0, index_base, index_count] {
    container.extend_from_slice(&value.to_le_bytes());
  }

  bytes.extend(new_chunk(OgfGeometryContainerChunk::CHUNK_ID, &container));

  bytes
}

/// Creates a visual that only links other visuals.
pub(crate) fn new_hierarchy(children: &[u32]) -> Vec<u8> {
  let mut bytes: Vec<u8> = new_header(1, 0);
  let mut links: Vec<u8> = (children.len() as u32).to_le_bytes().to_vec();

  for child in children {
    links.extend_from_slice(&child.to_le_bytes());
  }

  bytes.extend(new_chunk(OgfChildrenLinkChunk::CHUNK_ID, &links));

  bytes
}

/// Creates a visuals chunk from chunk payloads, numbered in order.
pub(crate) fn new_visuals(run: &[Vec<u8>]) -> LevelVisualsChunk {
  let mut body: Vec<u8> = Vec::new();

  for (index, visual) in run.iter().enumerate() {
    body.extend(new_chunk(index as u32, visual));
  }

  let level: Vec<u8> = new_chunk(LevelVisualsChunk::CHUNK_ID, &body);

  LevelFile::read_visuals_from_bytes(level)
    .expect("readable visuals")
    .expect("a run of visuals")
}

/// Creates a shader table from raw entries.
pub(crate) fn new_shaders(entries: &[&str]) -> LevelShadersChunk {
  LevelShadersChunk {
    entries: entries
      .iter()
      .map(|entry| xray_level::LevelShaderEntry::parse(entry))
      .collect(),
  }
}

/// Creates a tree that draws a range of the shared buffers, placed `at` along x.
pub(crate) fn new_tree(shader_id: u16, vertex_base: u32, vertex_count: u32, index_count: u32, at: f32) -> Vec<u8> {
  new_lit_tree(shader_id, vertex_base, vertex_count, index_count, at, [0.0, 0.0])
}

/// Creates a tree with a hemisphere scale and bias, as stored before the engine halves both.
pub(crate) fn new_lit_tree(
  shader_id: u16,
  vertex_base: u32,
  vertex_count: u32,
  index_count: u32,
  at: f32,
  hemi: [f32; 2],
) -> Vec<u8> {
  new_placed(
    // `MT_TREE_ST`.
    7,
    shader_id,
    vertex_base,
    vertex_count,
    index_count,
    at,
    hemi,
  )
}

/// Creates a tree of the given model type, placed `at` along x.
fn new_placed(
  model_type: u8,
  shader_id: u16,
  vertex_base: u32,
  vertex_count: u32,
  index_count: u32,
  at: f32,
  hemi: [f32; 2],
) -> Vec<u8> {
  let mut bytes: Vec<u8> = new_visual(model_type, shader_id, 0, vertex_base, vertex_count, 0, index_count);
  let mut definition: Vec<u8> = Vec::new();

  // Row major, with the translation in the fourth row.
  for value in [
    1.0f32, 0.0, 0.0, 0.0, //
    0.0, 1.0, 0.0, 0.0, //
    0.0, 0.0, 1.0, 0.0, //
    at, 0.0, 0.0, 1.0,
  ] {
    definition.extend_from_slice(&value.to_le_bytes());
  }

  // Scale, then bias, five floats each: colour, hemisphere, sun.
  for value in [0.0f32, 0.0, 0.0, hemi[0], 0.0, 0.0, 0.0, 0.0, hemi[1], 0.0] {
    definition.extend_from_slice(&value.to_le_bytes());
  }

  bytes.extend(new_chunk(OgfTreeDefinitionChunk::CHUNK_ID, &definition));

  bytes
}

/// Creates `r1_decl_vert`, xrLC's declaration of a vertex-lit surface, with a baked colour in place of a lightmap.
pub(crate) fn new_vertex_lit_declaration() -> Vec<u8> {
  let mut bytes: Vec<u8> = new_element(0, 2, 0, 0);

  bytes.extend(new_element(12, 4, 3, 0));
  bytes.extend(new_element(16, 4, 10, 0));
  bytes.extend(new_element(20, 6, 5, 0));
  bytes.extend(new_terminator());

  bytes
}

/// Creates a vertex-lit vertex with the given baked colour.
pub(crate) fn new_vertex_lit_vertex(x: f32, y: f32, z: f32, color: [u8; 4]) -> Vec<u8> {
  let mut bytes: Vec<u8> = x.to_le_bytes().to_vec();

  bytes.extend_from_slice(&y.to_le_bytes());
  bytes.extend_from_slice(&z.to_le_bytes());
  // Normal, in blue, green, red, alpha order.
  bytes.extend_from_slice(&[0, 128, 255, 77]);
  bytes.extend_from_slice(&color);
  bytes.extend_from_slice(&1024i16.to_le_bytes());
  bytes.extend_from_slice(&512i16.to_le_bytes());

  bytes
}

/// Creates xrLC's declaration of a tree: tangents, and a coordinate of four shorts whose last two are wind terms.
pub(crate) fn new_tree_declaration() -> Vec<u8> {
  let mut bytes: Vec<u8> = new_element(0, 2, 0, 0);

  bytes.extend(new_element(12, 4, 3, 0));
  bytes.extend(new_element(16, 4, 6, 0));
  bytes.extend(new_element(20, 4, 7, 0));
  bytes.extend(new_element(24, 7, 5, 0));
  bytes.extend(new_terminator());

  bytes
}

/// Creates a tree vertex with shorts 2048 and 1024 for its coordinate, over 2048, then wind terms 7 and 9.
pub(crate) fn new_tree_vertex(x: f32, y: f32, z: f32) -> Vec<u8> {
  let mut bytes: Vec<u8> = x.to_le_bytes().to_vec();

  bytes.extend_from_slice(&y.to_le_bytes());
  bytes.extend_from_slice(&z.to_le_bytes());
  bytes.extend_from_slice(&[0, 128, 255, 77]);
  bytes.extend_from_slice(&[0, 128, 255, 200]);
  bytes.extend_from_slice(&[255, 128, 0, 100]);

  for value in [2048i16, 1024, 7, 9] {
    bytes.extend_from_slice(&value.to_le_bytes());
  }

  bytes
}

/// Creates an `MT_LOD` visual over the given trees.
///
/// Its sphere is at (1, 2, 3) with radius 2. Facet `f` is a unit square in the plane `z = f`, with hemisphere byte 77
/// and sun byte 16.
pub(crate) fn new_lod(shader_id: u16, children: &[u32]) -> Vec<u8> {
  let mut header: Vec<u8> = vec![4, 6];

  header.extend_from_slice(&shader_id.to_le_bytes());

  for value in [-1.0f32, -2.0, -1.0, 1.0, 2.0, 1.0, 1.0, 2.0, 3.0, 2.0] {
    header.extend_from_slice(&value.to_le_bytes());
  }

  let mut bytes: Vec<u8> = new_chunk(OgfHeaderChunk::CHUNK_ID, &header);
  let mut links: Vec<u8> = (children.len() as u32).to_le_bytes().to_vec();

  for child in children {
    links.extend_from_slice(&child.to_le_bytes());
  }

  bytes.extend(new_chunk(OgfChildrenLinkChunk::CHUNK_ID, &links));

  let mut facets: Vec<u8> = Vec::new();

  for facet in 0..8 {
    for (x, y) in [(0.0f32, 0.0f32), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
      for value in [x, y, facet as f32, x, y] {
        facets.extend_from_slice(&value.to_le_bytes());
      }

      facets.extend_from_slice(&0x4d00_0000u32.to_le_bytes());
      facets.extend_from_slice(&[16, 0, 0, 0]);
    }
  }

  bytes.extend(new_chunk(xray_ogf::OgfLodDefinitionChunk::CHUNK_ID, &facets));

  bytes
}

/// Geometry of four lightmapped vertices, and the indices of two drawables of two vertices each.
pub(crate) fn new_geometry() -> Vec<u8> {
  new_geometry_fixture(
    &[GeomBuffer {
      declaration: new_lightmapped_declaration(),
      vertices: vec![
        new_lightmapped_vertex(0.0, 0.0, 1.0),
        new_lightmapped_vertex(1.0, 0.0, 2.0),
        new_lightmapped_vertex(0.0, 1.0, 3.0),
        new_lightmapped_vertex(1.0, 1.0, 4.0),
      ],
    }],
    &[0, 1, 0, 1, 1, 0],
  )
}

/// Geometry of a tree of two vertices.
pub(crate) fn new_tree_geometry() -> Vec<u8> {
  new_geometry_fixture(
    &[GeomBuffer {
      declaration: new_tree_declaration(),
      vertices: vec![new_tree_vertex(0.0, 0.0, 0.0), new_tree_vertex(1.0, 0.0, 0.0)],
    }],
    &[0, 1, 0],
  )
}

/// Imports the sector of the first visual.
pub(crate) fn import_sector(
  run: &LevelVisualsChunk,
  table: Option<&LevelShadersChunk>,
  geometry: Vec<u8>,
) -> ImportedSector {
  XraySectorImport::new(run, table, &new_open_geometry(geometry), &Arc::default())
    .import(0, &LevelSectorComposition::of(run, 0))
}

/// Two windows over four vertices: one triangle first, then the two triangles of the finest level.
const PROGRESSIVE_INDICES: [u16; 9] = [0, 1, 2, 0, 1, 2, 1, 3, 2];

/// Windows over [`PROGRESSIVE_INDICES`], finest first.
pub(crate) const PROGRESSIVE_WINDOWS: [Window; 2] = [(3, 2, 4), (0, 1, 3)];

/// Geometry of a progressive mesh of four vertices, with the level's window `tables`.
pub(crate) fn new_progressive_geometry(is_tree: bool, tables: &[&[Window]]) -> Vec<u8> {
  let vertices: Vec<Vec<u8>> = (0..4)
    .map(|index| {
      let at: f32 = index as f32;

      if is_tree {
        new_tree_vertex(at, 0.0, 0.0)
      } else {
        new_lightmapped_vertex(at, 0.0, 0.0)
      }
    })
    .collect();
  let declaration: Vec<u8> = if is_tree {
    new_tree_declaration()
  } else {
    new_lightmapped_declaration()
  };
  let indices: Vec<u16> = if tables.iter().any(|table| table.len() > 2) {
    [0u16, 1, 2].repeat(10)
  } else {
    PROGRESSIVE_INDICES.to_vec()
  };
  let mut bytes: Vec<u8> = new_geometry_fixture(&[GeomBuffer { declaration, vertices }], &indices);

  if !tables.is_empty() {
    bytes.extend(new_slide_windows(tables));
  }

  bytes
}
