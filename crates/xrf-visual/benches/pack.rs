//! What packing a level's sector and its grass costs, over a level made here.
//!
//! - **Sector.** One outdoor sector the size of marsh's: a hierarchy reaching 10,000 drawable tiles of 16² quads in the
//!   vertex-lit declaration, 2.9 million vertices in all. A compiled level puts nearly everything in one such sector.
//! - **Grass.** A detail grid of 490,000 slots planting a dozen objects on a collision floor of 245,000 faces, about
//!   Zaton's.

use std::hint::black_box;
use std::time::Duration;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use xrf_chunk::{ChunkWriter, InMemoryChunkDataSource};
use xrf_level::{
  DetailModel, DetailVertex, LevelCformFace, LevelCformGeometry, LevelDetailsFile, LevelDetailsHeader,
  LevelDetailsSlot, LevelGeomPacker, LevelGeomRange, LevelGeomSource, LevelGeomVertexElement, LevelHeaderChunk,
  LevelSectorComposition, LevelVertexDeclaration, LevelVertexLayout, LevelVertexStored, LevelVisual, LevelVisualsChunk,
};
use xrf_math::{Aabb, Sphere, Vector3d};
use xrf_ogf::{OgfGeometryContainerChunk, OgfHeaderChunk};
use xrf_visual::{DetailsPacker, SectorAttributes, SectorPacker};

/// Quads a side of one drawable tile.
const TILE: u32 = 16;

/// Tiles a side of the sector.
const TILES: u32 = 100;

/// Slots a side of the detail grid, two metres each.
const DETAIL_SIDE: u32 = 700;

/// Metres a side of one collision cell under the grass.
const CELL: f32 = 4.0;

/// Objects the detail library holds.
const DETAIL_OBJECTS: u8 = 12;

fn header(model_type: u8, shader: u16) -> OgfHeaderChunk {
  OgfHeaderChunk {
    version: 4,
    model_type,
    shader_id: shader,
    bounding_box: Aabb {
      min: Vector3d::new(0.0, 0.0, 0.0),
      max: Vector3d::new(0.0, 0.0, 0.0),
    },
    bounding_sphere: Sphere {
      center: Vector3d::new(0.0, 0.0, 0.0),
      radius: 0.0,
    },
  }
}

fn visual(header: OgfHeaderChunk, geometry: Option<OgfGeometryContainerChunk>, children: Vec<u32>) -> LevelVisual {
  LevelVisual {
    header,
    texture: None,
    geometry,
    fastpath: None,
    children,
    tree: None,
    lod: None,
    swi: None,
    swi_container: None,
  }
}

/// The vertices of the tile at `tile_x`, `tile_z`, a metre apart, written in `layout`.
fn tile_vertices(layout: &LevelVertexLayout, tile_x: u32, tile_z: u32) -> Vec<u8> {
  let stride: usize = layout.get_stride() as usize;
  let side: u32 = TILE + 1;
  let mut bytes: Vec<u8> = vec![0; (side * side) as usize * stride];

  for (index, vertex) in bytes.chunks_exact_mut(stride).enumerate() {
    let (x, z): (u32, u32) = (index as u32 / side, index as u32 % side);
    let noise: u8 = (x.wrapping_mul(0x9E37_79B1) ^ z.wrapping_mul(0x85EB_CA77)) as u8;

    LevelVertexStored {
      position: Vector3d::new((tile_x * TILE + x) as f32, 0.0, (tile_z * TILE + z) as f32),
      normal: Some([128, 255, 128, noise]),
      tangent: Some([255, 128, 128, noise]),
      binormal: Some([128, 128, 255, noise]),
      color: Some([noise, noise, noise, 255]),
      texture_coordinate: Some([(x * 512) as i16, (z * 512) as i16, 0, 0]),
      lightmap_coordinate: None,
    }
    .write_into(layout, vertex)
    .expect("a vertex-lit vertex");
  }

  bytes
}

/// The indices of one tile: two triangles a quad.
fn tile_indices() -> Vec<u16> {
  let side: u32 = TILE + 1;

  (0..TILE * TILE)
    .flat_map(|quad| {
      let corner: u32 = quad / TILE * side + quad % TILE;

      [
        corner,
        corner + 1,
        corner + side,
        corner + side,
        corner + 1,
        corner + side + 1,
      ]
      .map(|index| index as u16)
    })
    .collect()
}

/// The sector's geometry and visuals: a hierarchy at index 0 reaching every tile.
fn sector() -> (LevelGeomSource<InMemoryChunkDataSource>, LevelVisualsChunk) {
  let declaration: Vec<LevelGeomVertexElement> = LevelVertexDeclaration::get_vertex_lit();
  let layout: LevelVertexLayout = LevelVertexLayout::of_declaration(&declaration).expect("a vertex-lit layout");
  let indices: Vec<u16> = tile_indices();
  let mut packer: LevelGeomPacker = LevelGeomPacker::default();
  let mut visuals: Vec<LevelVisual> = vec![visual(header(1, 0), None, (1..=TILES * TILES).collect())];

  for tile in 0..TILES * TILES {
    let vertices: LevelGeomRange = packer
      .add_vertices(&declaration, &tile_vertices(&layout, tile / TILES, tile % TILES))
      .expect("a tile packs");
    let ranged: LevelGeomRange = packer.add_indices(&indices).expect("a tile's indices pack");

    visuals.push(visual(
      header(0, (tile % 64) as u16),
      Some(OgfGeometryContainerChunk {
        vertex_buffer_id: vertices.buffer,
        vertex_base: vertices.start,
        vertex_count: (TILE + 1) * (TILE + 1),
        index_buffer_id: ranged.buffer,
        index_base: ranged.start,
        index_count: indices.len() as u32,
      }),
      Vec::new(),
    ));
  }

  let mut writer: ChunkWriter = ChunkWriter::new();

  packer
    .into_buffers(
      LevelHeaderChunk {
        xrlc_version: 14,
        xrlc_quality: 0,
      },
      Vec::new(),
    )
    .write(&mut writer)
    .expect("written geometry");

  (
    LevelGeomSource::open_from_bytes(writer.buffer).expect("readable geometry"),
    LevelVisualsChunk { visuals },
  )
}

fn detail_object(index: u8) -> DetailModel {
  let corner = |x: f32, y: f32| DetailVertex {
    position: Vector3d::new(x, y, 0.0),
    u: x,
    v: y,
  };

  DetailModel {
    shader: String::from("details\\blend"),
    texture: format!("detail\\detail_grass_{index}"),
    flags: 0,
    min_scale: 0.5,
    max_scale: 1.5,
    vertices: vec![corner(0.0, 0.0), corner(1.0, 0.0), corner(0.0, 1.0), corner(1.0, 1.0)],
    indices: vec![0, 1, 2, 2, 1, 3],
  }
}

/// The slot at `cell`: a metre below the floor and two metres tall, as the detail compiler fits it to the ground, each
/// corner planting one of the objects or nothing, under hashed densities and light.
fn detail_slot(cell: u32) -> [u32; LevelDetailsSlot::WORDS] {
  /// The packed base height of -1 m (`(-1 + 200) / 0.2`) and height of 2 m (`2 / 0.1`).
  const HEIGHTS: u32 = 995 | (20 << 12);

  let hash = |salt: u32| (cell ^ salt).wrapping_mul(0x9E37_79B1) ^ cell.wrapping_mul(0x85EB_CA77);
  let words: [u32; LevelDetailsSlot::WORDS] = [(hash(1) & !0xF_FFFF) | HEIGHTS, hash(2), hash(3), hash(4)];

  (0..LevelDetailsSlot::CORNERS).fold(words, |words, corner| {
    let pick: u32 = (hash(corner as u32 + 5) >> 24) % (u32::from(DETAIL_OBJECTS) + 4);
    let object: u8 = if pick < u32::from(DETAIL_OBJECTS) {
      pick as u8
    } else {
      LevelDetailsSlot::EMPTY_ID
    };

    LevelDetailsSlot::with_object(words, corner, object)
  })
}

fn details() -> LevelDetailsFile {
  LevelDetailsFile {
    header: LevelDetailsHeader {
      version: LevelDetailsFile::CURRENT_VERSION,
      object_count: u32::from(DETAIL_OBJECTS),
      offset_x: (DETAIL_SIDE / 2).cast_signed(),
      offset_z: (DETAIL_SIDE / 2).cast_signed(),
      size_x: DETAIL_SIDE,
      size_z: DETAIL_SIDE,
    },
    objects: (0..DETAIL_OBJECTS).map(detail_object).collect(),
    slots: (0..DETAIL_SIDE * DETAIL_SIDE).map(detail_slot).collect(),
  }
}

/// The collision floor under the whole detail grid, centred on the origin, two faces a cell.
fn collision() -> LevelCformGeometry {
  let extent: f32 = DETAIL_SIDE as f32 * 2.0;
  let cells: u32 = (extent / CELL) as u32;
  let side: u32 = cells + 1;
  let vertices: Vec<Vector3d<f32>> = (0..side * side)
    .map(|index| {
      Vector3d::new(
        (index / side) as f32 * CELL - extent / 2.0,
        0.0,
        (index % side) as f32 * CELL - extent / 2.0,
      )
    })
    .collect();
  let faces: Vec<LevelCformFace> = (0..cells * cells)
    .flat_map(|cell| {
      let corner: u32 = cell / cells * side + cell % cells;

      [
        [corner, corner + 1, corner + side],
        [corner + side, corner + 1, corner + side + 1],
      ]
      .map(|vertices| LevelCformFace {
        vertices,
        material: (cell % 40) as u16,
        is_shadow_suppressed: false,
        is_wallmark_suppressed: false,
        sector: 0,
      })
    })
    .collect();

  LevelCformGeometry::new(vertices, faces).expect("a floor naming its own vertices")
}

fn bench_pack(criterion: &mut Criterion) {
  let (source, visuals): (LevelGeomSource<InMemoryChunkDataSource>, LevelVisualsChunk) = sector();
  let composition: LevelSectorComposition = LevelSectorComposition::of(&visuals, 0);
  let packer: SectorPacker<'_, InMemoryChunkDataSource> = SectorPacker::new(&visuals, None, &source);
  let wanted: SectorAttributes = SectorAttributes {
    normals: true,
    tangents: true,
    binormals: true,
    uvs: true,
    lightmap_uvs: true,
    colors: true,
  };
  let packed = packer.pack(0, &composition, wanted);

  assert_eq!(
    composition.drawables.len(),
    (TILES * TILES) as usize,
    "the hierarchy reaches every tile"
  );
  assert!(packed.description.skipped.is_empty(), "every tile packs");

  let mut group = criterion.benchmark_group("pack");

  group.sample_size(10);
  group.throughput(Throughput::Elements(source.get_file().get_vertices_count()));
  group.bench_function("sector", |bencher| {
    bencher.iter(|| black_box(packer.pack(0, black_box(&composition), wanted).buffer.len()));
  });

  let details: LevelDetailsFile = details();
  let collision: LevelCformGeometry = collision();
  let is_passable = |_: u16| false;
  let packer: DetailsPacker<'_> = DetailsPacker::new(&details, &collision, &is_passable);
  let planted: u64 = details.get_planted_slots_count();

  assert_eq!(
    u64::from(packer.pack().description.slot_count),
    planted,
    "every planted slot to find the floor"
  );

  group.throughput(Throughput::Elements(planted));
  group.bench_function("details", |bencher| {
    bencher.iter(|| black_box(packer.pack().buffer.len()));
  });
  group.finish();
}

fn configure() -> Criterion {
  Criterion::default()
    .warm_up_time(Duration::from_secs(1))
    .measurement_time(Duration::from_secs(3))
}

criterion_group! {
  name = benches;
  config = configure();
  targets = bench_pack
}
criterion_main!(benches);
