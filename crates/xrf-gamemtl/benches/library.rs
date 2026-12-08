//! What the game material library costs to read and write, once per tool run or level build that loads it, and to look
//! up in, once per surface, bone or collision face a build, decompile or verifier names a material for.

use std::hint::black_box;

use criterion::{BatchSize, Criterion, Throughput, criterion_group, criterion_main};
use xrf_chunk::ChunkWriter;
use xrf_gamemtl::{GameMtlFile, GameMtlMaterial, GameMtlPair};

/// Materials and pairs the shipped library holds: 63 materials and 1421 of their 2016 possible pairs.
const MATERIALS: u32 = 63;
const PAIRS: usize = 1421;

/// A library shaped as the shipped one is: every material described, and pairs whose lists of four sounds and an effect
/// run about the shipped 166 bytes a pair.
fn library() -> GameMtlFile {
  let materials: Vec<GameMtlMaterial> = (0..MATERIALS)
    .map(|id| {
      let mut material: GameMtlMaterial = GameMtlMaterial::new(id, format!("materials\\surface_{id:02}"));

      material.description = Some(format!("Surface number {id}, as the editor describes it"));
      material.flags = if id % 2 == 0 { GameMtlMaterial::FLAG_DYNAMIC } else { 0 };
      material
    })
    .collect();
  let pairs: Vec<GameMtlPair> = (0..MATERIALS)
    .flat_map(|a| (a..MATERIALS).map(move |b| [a, b]))
    .take(PAIRS)
    .zip(0_u32..)
    .map(|([a, b], id)| {
      let mut pair: GameMtlPair = GameMtlPair::new(id, a, b);

      pair.step_sounds = (1..=4)
        .map(|step| format!("material\\human\\step\\surface_{b:02}_{step}"))
        .collect::<Vec<String>>()
        .join(",");
      pair.collide_particles = format!("phy_fx\\generic_dust_{:02}", a % 4);
      pair
    })
    .collect();

  GameMtlFile::new(materials, pairs)
}

fn bytes(library: &GameMtlFile) -> Vec<u8> {
  let mut writer: ChunkWriter = ChunkWriter::new();

  library.write(&mut writer).expect("writes");

  writer.buffer
}

fn bench_file(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("file");
  let library: GameMtlFile = library();
  let bytes: Vec<u8> = bytes(&library);

  assert_eq!(GameMtlFile::read_from_bytes(bytes.clone()).expect("reads"), library);

  group.throughput(Throughput::Bytes(bytes.len() as u64));
  group.bench_function("read_from_bytes", |bencher| {
    bencher.iter_batched(
      || bytes.clone(),
      |bytes| black_box(GameMtlFile::read_from_bytes(bytes).expect("reads")),
      BatchSize::LargeInput,
    );
  });
  group.bench_function("write", |bencher| {
    bencher.iter(|| {
      let mut writer: ChunkWriter = ChunkWriter::new();

      black_box(&library).write(&mut writer).expect("writes");
      black_box(writer.buffer)
    });
  });

  group.finish();
}

fn bench_lookup(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("lookup");
  let library: GameMtlFile = library();
  let last: u32 = MATERIALS - 1;
  let name: &str = "MATERIALS\\SURFACE_62";
  let pair: &GameMtlPair = library.pairs.last().expect("a pair");
  let [a, b] = [pair.material_b, pair.material_a];

  assert_eq!(library.find_material(last).map(|material| material.id), Some(last));
  assert_eq!(
    library.find_material_by_name(name).map(|material| material.id),
    Some(last)
  );
  assert_eq!(library.find_pair(a, b).map(|pair| pair.id), Some(pair.id));

  group.throughput(Throughput::Elements(1));
  // The last of each, which a linear search reaches after all the others.
  group.bench_function("find_material/last", |bencher| {
    bencher.iter(|| black_box(black_box(&library).find_material(black_box(last))));
  });
  group.bench_function("find_material_by_name/last", |bencher| {
    bencher.iter(|| black_box(black_box(&library).find_material_by_name(black_box(name))));
  });
  group.bench_function("find_pair/last", |bencher| {
    bencher.iter(|| black_box(black_box(&library).find_pair(black_box(a), black_box(b))));
  });
  group.bench_function("get_list_entries/step_sounds", |bencher| {
    bencher.iter(|| black_box(black_box(&library).get_list_entries(|pair| &pair.step_sounds)));
  });
  group.bench_function("split_list", |bencher| {
    bencher.iter(|| black_box(GameMtlPair::split_list(black_box(&pair.step_sounds))));
  });
  group.bench_function("get_acoustics/unlisted", |bencher| {
    let material: &GameMtlMaterial = library.find_material(last).expect("a material");

    bencher.iter(|| black_box(black_box(material).get_acoustics()));
  });

  group.finish();
}

criterion_group!(benches, bench_file, bench_lookup);
criterion_main!(benches);
