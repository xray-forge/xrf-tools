//! What packing a level's sector and its grass costs, over a level made here.
//!
//! - **Sector.** One outdoor sector the size of marsh's: a hierarchy reaching 10,000 drawable tiles of 16² quads in the
//!   vertex-lit declaration, 2.9 million vertices in all. A compiled level puts nearly everything in one such sector.
//! - **Grass.** A detail grid of 490,000 slots planting a dozen objects on a collision floor of 245,000 faces, about
//!   Zaton's.

use std::hint::black_box;

use xrf_bench::{Criterion, Throughput, bench_main};
use xrf_chunk::{ChunkWriter, InMemoryChunkDataSource};
use xrf_level::fixtures::{LevelCollisionFixture, LevelDetailsFixture, LevelFloor, LevelFloorFixture};
use xrf_level::{LevelCformGeometry, LevelDetailsFile, LevelGeomSource, LevelSectorComposition};
use xrf_visual::{DetailsPacker, SectorAttributes, SectorPacker};

/// The sector's tiles.
const FLOOR: LevelFloorFixture = LevelFloorFixture { tile: 16, tiles: 100 };

/// The detail grid, its slots two metres a side.
const DETAILS: LevelDetailsFixture = LevelDetailsFixture { side: 700 };

/// The collision floor under the whole detail grid, four metres a cell.
const COLLISION: LevelCollisionFixture = LevelCollisionFixture {
  cells: DETAILS.side / 2,
  cell_size: 4.0,
  origin: -(DETAILS.side as f32),
};

fn bench_pack(criterion: &mut Criterion) {
  let floor: LevelFloor = FLOOR.render();
  let mut writer: ChunkWriter = ChunkWriter::new();

  floor.buffers.write(&mut writer).expect("written geometry");

  let source: LevelGeomSource<InMemoryChunkDataSource> =
    LevelGeomSource::open_from_bytes(writer.buffer).expect("readable geometry");
  let composition: LevelSectorComposition = LevelSectorComposition::of(&floor.visuals, FLOOR.get_tiles_count());
  let packer: SectorPacker<'_, InMemoryChunkDataSource> = SectorPacker::new(&floor.visuals, None, &source);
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
    FLOOR.get_tiles_count() as usize,
    "the hierarchy reaches every tile"
  );
  assert!(packed.description.skipped.is_empty(), "every tile packs");

  let mut group = criterion.benchmark_group("pack");

  group.sample_size(10);
  group.throughput(Throughput::Elements(source.get_file().get_vertices_count()));
  group.bench_function("sector", |bencher| {
    bencher.iter(|| black_box(packer.pack(0, black_box(&composition), wanted).buffer.len()));
  });

  let details: LevelDetailsFile = DETAILS.render();
  let collision: LevelCformGeometry = COLLISION.render();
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

bench_main!(bench_pack);
