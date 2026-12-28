//! Costs of reading, writing and serving a level's render geometry, and of surveying its surface materials.
//!
//! The generated level is a flat floor about the size of Zaton's `level.geom`, one drawable visual per tile, over a
//! coarser collision form for the survey's probes.

use std::hint::black_box;

use xray_chunk::{ChunkWriter, InMemoryChunkDataSource};
use xray_level::fixtures::{LevelCollisionFixture, LevelFloor, LevelFloorFixture};
use xray_level::{
  LevelCformGeometry, LevelGeomBuffers, LevelGeomFile, LevelGeomPacker, LevelGeomSource, LevelGeomVertexElement,
  LevelSurfaceMaterials, LevelVertexDeclaration,
};
use xrf_bench::{BatchSize, Criterion, Throughput, bench_main};

/// 36² visuals of 33² vertices are 1.41 million vertices and 8 million indices.
const FLOOR: LevelFloorFixture = LevelFloorFixture { tile: 32, tiles: 36 };

/// Collision form under the floor, with two-metre cells.
const COLLISION: LevelCollisionFixture = LevelCollisionFixture {
  cells: FLOOR.tiles * FLOOR.tile / 2,
  cell_size: 2.0,
  origin: 0.0,
};

/// Floor tiles as the packer takes them.
struct Tiles {
  declaration: Vec<LevelGeomVertexElement>,
  vertices: Vec<Vec<u8>>,
  indices: Vec<u16>,
}

fn bench_geom(criterion: &mut Criterion) {
  let floor: LevelFloor = FLOOR.render();
  let mut writer: ChunkWriter = ChunkWriter::new();

  floor.buffers.write(&mut writer).expect("written geometry");

  let bytes: Vec<u8> = writer.buffer;
  let source: LevelGeomSource<InMemoryChunkDataSource> =
    LevelGeomSource::open_from_bytes(bytes.clone()).expect("readable geometry");
  let vertices: u64 = source.get_file().get_vertices_count();

  assert_eq!(
    vertices,
    u64::from(FLOOR.get_tiles_count() * FLOOR.get_tile_vertices_count()),
    "every tile packed"
  );

  let tiles: Tiles = Tiles {
    declaration: LevelVertexDeclaration::get_vertex_lit(),
    vertices: (0..FLOOR.get_tiles_count())
      .map(|tile| FLOOR.render_tile_vertices(tile))
      .collect(),
    indices: FLOOR.render_tile_indices(),
  };
  let mut group = criterion.benchmark_group("geom");

  group.throughput(Throughput::Elements(vertices));
  // Cloned outside the measurement, since the read takes the bytes by value.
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

      for vertices in &tiles.vertices {
        black_box(packer.add_vertices(&tiles.declaration, vertices).expect("a tile packs"));
        black_box(packer.add_indices(&tiles.indices).expect("a tile's indices pack"));
      }

      black_box(packer)
    });
  });
  // Reads every visual's range, as the surface survey does.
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

  let collision: LevelCformGeometry = COLLISION.render();
  let mut group = criterion.benchmark_group("surface");

  group.sample_size(10);
  group.throughput(Throughput::Elements(
    tiles.indices.len() as u64 / 3 * u64::from(FLOOR.get_tiles_count()),
  ));
  group.bench_function("survey", |bencher| {
    bencher.iter(|| {
      let survey: LevelSurfaceMaterials =
        LevelSurfaceMaterials::survey(black_box(&floor.visuals), black_box(&source), black_box(&collision));

      assert_eq!(survey.unread_visuals, 0, "every visual to be read");
      assert_eq!(
        survey.surfaces.len(),
        LevelFloorFixture::SHADERS as usize,
        "every shader to be surveyed"
      );
      black_box(survey)
    });
  });
  group.finish();
}

bench_main!(bench_geom);
