//! What reading, writing and serving a level's render geometry cost, and what the surface survey that probes it against
//! the collision form costs, over a level made here.
//!
//! The level is a flat floor of square tiles, each one drawable visual of `TILE`² quads in the vertex-lit declaration,
//! about the vertices and indices of Zaton's `level.geom`. The collision form lies under it, coarser, as the survey's
//! probes find it on a shipped level. The survey reads its ranges through the geometry, so both live in this file.

use std::hint::black_box;
use std::time::Duration;

use criterion::{BatchSize, Criterion, Throughput, criterion_group, criterion_main};
use xrf_chunk::{ChunkWriter, InMemoryChunkDataSource};
use xrf_level::{
  LevelCformFace, LevelCformGeometry, LevelGeomBuffers, LevelGeomFile, LevelGeomPacker, LevelGeomRange,
  LevelGeomSource, LevelGeomVertexElement, LevelHeaderChunk, LevelSurfaceMaterials, LevelVertexDeclaration,
  LevelVertexLayout, LevelVertexStored, LevelVisual, LevelVisualsChunk,
};
use xrf_math::{Aabb, Sphere, Vector3d};
use xrf_ogf::{OgfGeometryContainerChunk, OgfHeaderChunk};

/// Quads a side of one visual's tile.
const TILE: u32 = 32;

/// Tiles a side of the floor: 36² visuals of 33² vertices is 1.41 million vertices and 8 million indices.
const TILES: u32 = 36;

/// Metres a side of one collision cell.
const CELL: f32 = 2.0;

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

/// The indices of one tile: two upward-facing triangles a quad.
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

/// One drawable visual naming its ranges, as xrLC writes it.
fn visual(
  shader: u16,
  vertices: LevelGeomRange,
  indices: LevelGeomRange,
  vertex_count: u32,
  index_count: u32,
) -> LevelVisual {
  LevelVisual {
    header: OgfHeaderChunk {
      version: 4,
      model_type: 0,
      shader_id: shader,
      bounding_box: Aabb {
        min: Vector3d::new(0.0, 0.0, 0.0),
        max: Vector3d::new(0.0, 0.0, 0.0),
      },
      bounding_sphere: Sphere {
        center: Vector3d::new(0.0, 0.0, 0.0),
        radius: 0.0,
      },
    },
    texture: None,
    geometry: Some(OgfGeometryContainerChunk {
      vertex_buffer_id: vertices.buffer,
      vertex_base: vertices.start,
      vertex_count,
      index_buffer_id: indices.buffer,
      index_base: indices.start,
      index_count,
    }),
    fastpath: None,
    children: Vec::new(),
    tree: None,
    lod: None,
    swi: None,
    swi_container: None,
  }
}

/// Every tile's vertices, packed as xrLC packs them, and the visuals naming them.
struct Floor {
  declaration: Vec<LevelGeomVertexElement>,
  tiles: Vec<Vec<u8>>,
  indices: Vec<u16>,
  buffers: LevelGeomBuffers,
  visuals: LevelVisualsChunk,
}

fn floor() -> Floor {
  let declaration: Vec<LevelGeomVertexElement> = LevelVertexDeclaration::get_vertex_lit();
  let layout: LevelVertexLayout = LevelVertexLayout::of_declaration(&declaration).expect("a vertex-lit layout");
  let tiles: Vec<Vec<u8>> = (0..TILES * TILES)
    .map(|tile| tile_vertices(&layout, tile / TILES, tile % TILES))
    .collect();
  let indices: Vec<u16> = tile_indices();
  let mut packer: LevelGeomPacker = LevelGeomPacker::default();
  let vertex_count: u32 = (TILE + 1) * (TILE + 1);
  let visuals: Vec<LevelVisual> = (0u16..)
    .zip(&tiles)
    .map(|(shader, tile)| {
      let vertices: LevelGeomRange = packer.add_vertices(&declaration, tile).expect("a tile packs");
      let ranged: LevelGeomRange = packer.add_indices(&indices).expect("a tile's indices pack");

      visual(shader % 64, vertices, ranged, vertex_count, indices.len() as u32)
    })
    .collect();

  Floor {
    buffers: packer.into_buffers(
      LevelHeaderChunk {
        xrlc_version: 14,
        xrlc_quality: 0,
      },
      Vec::new(),
    ),
    declaration,
    tiles,
    indices,
    visuals: LevelVisualsChunk { visuals },
  }
}

/// The collision form under the floor, two faces a cell.
fn collision() -> LevelCformGeometry {
  let cells: u32 = TILES * TILE / CELL as u32;
  let side: u32 = cells + 1;
  let vertices: Vec<Vector3d<f32>> = (0..side * side)
    .map(|index| Vector3d::new((index / side) as f32 * CELL, 0.0, (index % side) as f32 * CELL))
    .collect();
  let faces: Vec<LevelCformFace> = (0..cells * cells)
    .flat_map(|cell| {
      let corner: u32 = cell / cells * side + cell % cells;

      [
        [corner, corner + 1, corner + side],
        [corner + side, corner + 1, corner + side + 1],
      ]
      .into_iter()
      .enumerate()
      .map(move |(half, vertices)| LevelCformFace {
        vertices,
        material: ((cell * 2 + half as u32) % 40) as u16,
        is_shadow_suppressed: false,
        is_wallmark_suppressed: false,
        sector: 0,
      })
    })
    .collect();

  LevelCformGeometry::new(vertices, faces).expect("a floor naming its own vertices")
}

fn bench_geom(criterion: &mut Criterion) {
  let floor: Floor = floor();
  let mut writer: ChunkWriter = ChunkWriter::new();

  floor.buffers.write(&mut writer).expect("written geometry");

  let bytes: Vec<u8> = writer.buffer;
  let source: LevelGeomSource<InMemoryChunkDataSource> =
    LevelGeomSource::open_from_bytes(bytes.clone()).expect("readable geometry");
  let vertices: u64 = source.get_file().get_vertices_count();

  assert_eq!(
    vertices,
    u64::from(TILES * TILES * (TILE + 1) * (TILE + 1)),
    "every tile packed"
  );

  let mut group = criterion.benchmark_group("geom");

  group.throughput(Throughput::Elements(vertices));
  // The bytes are cloned outside the measurement, since a read takes them by value as a level open does.
  group.bench_function("read_layout", |bencher| {
    bencher.iter_batched(
      || bytes.clone(),
      |bytes| {
        black_box(
          LevelGeomFile::read_from_bytes(bytes)
            .expect("readable geometry")
            .get_vertices_count(),
        )
      },
      BatchSize::LargeInput,
    );
  });
  group.bench_function("read_whole", |bencher| {
    bencher.iter_batched(
      || bytes.clone(),
      |bytes| {
        black_box(
          LevelGeomBuffers::read_from_bytes(bytes)
            .expect("readable geometry")
            .vertex_buffers
            .len(),
        )
      },
      BatchSize::LargeInput,
    );
  });
  group.bench_function("write", |bencher| {
    bencher.iter(|| {
      let mut writer: ChunkWriter = ChunkWriter::new();

      black_box(&floor.buffers).write(&mut writer).expect("written geometry");
      black_box(writer.buffer.len())
    });
  });
  group.bench_function("pack", |bencher| {
    bencher.iter(|| {
      let mut packer: LevelGeomPacker = LevelGeomPacker::default();

      for tile in &floor.tiles {
        black_box(packer.add_vertices(&floor.declaration, tile).expect("a tile packs"));
        black_box(packer.add_indices(&floor.indices).expect("a tile's indices pack"));
      }

      black_box(packer)
    });
  });
  // Every visual's range, as the surface survey and the sector packer read them.
  group.bench_function("read_vertices", |bencher| {
    bencher.iter(|| {
      floor
        .visuals
        .visuals
        .iter()
        .filter_map(|visual| visual.geometry.as_ref())
        .map(|range| {
          source
            .read_vertices(range.vertex_buffer_id, range.vertex_base, range.vertex_count)
            .expect("a visual's vertices")
            .len()
        })
        .sum::<usize>()
    });
  });
  group.bench_function("read_indices", |bencher| {
    bencher.iter(|| {
      floor
        .visuals
        .visuals
        .iter()
        .filter_map(|visual| visual.geometry.as_ref())
        .map(|range| {
          source
            .read_indices(range.index_buffer_id, range.index_base, range.index_count)
            .expect("a visual's indices")
            .len()
        })
        .sum::<usize>()
    });
  });
  group.finish();

  let collision: LevelCformGeometry = collision();
  let mut group = criterion.benchmark_group("surface");

  group.sample_size(10);
  group.throughput(Throughput::Elements(
    floor.indices.len() as u64 / 3 * u64::from(TILES * TILES),
  ));
  group.bench_function("survey", |bencher| {
    bencher.iter(|| {
      let survey: LevelSurfaceMaterials =
        LevelSurfaceMaterials::survey(black_box(&floor.visuals), black_box(&source), black_box(&collision));

      assert_eq!(survey.unread_visuals, 0, "every visual to be read");
      assert_eq!(survey.surfaces.len(), 64, "every shader to be surveyed");
      black_box(survey)
    });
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
  targets = bench_geom
}
criterion_main!(benches);
