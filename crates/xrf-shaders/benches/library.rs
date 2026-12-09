//! What reading a blender library and finding blenders in it cost, over a library made here.
//!
//! The library holds 800 blenders, about a modded `shaders.xr`'s (191 KB), mixing the classes the game ships: models,
//! cut-out level geometry, trees, detailed terrain, LODs and particles. Built from the crate's own `fixtures` feature,
//! so the bench runs with `--features fixtures`.

use std::hint::black_box;
use std::time::Duration;

use criterion::{BatchSize, Criterion, Throughput, criterion_group, criterion_main};
use xrf_shaders::ShaderLibraryFile;
use xrf_shaders::fixtures::{ShaderBlenderFixture, ShaderLibraryFixture};

/// Blenders the library holds.
const BLENDERS: usize = 800;

/// Blender `index`, of a class picked by its index.
fn blender(index: usize) -> ShaderBlenderFixture {
  let name: String = format!("bench\\blender_{index:03}");

  match index % 6 {
    0 => ShaderBlenderFixture::model(&name),
    1 => ShaderBlenderFixture::level_aref(&name),
    2 => ShaderBlenderFixture::tree(&name),
    3 => ShaderBlenderFixture::level_detailed(&name, "detail\\detail_grnd_grass"),
    4 => ShaderBlenderFixture::object_lod(&name),
    _ => ShaderBlenderFixture::particle(&name, 2),
  }
}

fn bench_library(criterion: &mut Criterion) {
  let blenders: Vec<ShaderBlenderFixture> = (0..BLENDERS).map(blender).collect();
  let bytes: Vec<u8> = ShaderLibraryFixture::library(&blenders).expect("a written library");
  let library: ShaderLibraryFile = ShaderLibraryFile::read_from_bytes(bytes.clone()).expect("a readable library");
  let names: Vec<String> = (0..BLENDERS)
    .map(|index| format!("bench\\blender_{index:03}"))
    .collect();

  assert_eq!(library.blenders_count(), BLENDERS, "every blender read");

  let mut group = criterion.benchmark_group("library");

  group.throughput(Throughput::Elements(BLENDERS as u64));
  // The bytes are cloned outside the measurement, since the read takes them by value as a level open does.
  group.bench_function("read", |bencher| {
    bencher.iter_batched(
      || bytes.clone(),
      |bytes| {
        black_box(
          ShaderLibraryFile::read_from_bytes(bytes)
            .expect("a readable library")
            .blenders_count(),
        )
      },
      BatchSize::SmallInput,
    );
  });
  group.bench_function("find", |bencher| {
    bencher.iter(|| {
      names
        .iter()
        .filter(|name| library.find_blender(black_box(name)).is_some())
        .count()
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
  targets = bench_library
}
criterion_main!(benches);
