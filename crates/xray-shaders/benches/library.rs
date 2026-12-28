//! Costs of reading a blender library and of finding blenders in it.
//!
//! The generated library holds 800 blenders, about as many as a modded `shaders.xr` of 191 KB, across the classes the
//! game ships: models, cut-out level geometry, trees, detailed terrain, LODs and particles.

use std::hint::black_box;

use xray_shaders::ShaderLibraryFile;
use xray_shaders::fixtures::{ShaderBlenderFixture, ShaderLibraryFixture};
use xrf_bench::{BatchSize, Criterion, Throughput, bench_main};

/// Blenders in the library.
const BLENDERS: usize = 800;

/// Creates blender `index`, of a class picked by its index.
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
  // Cloned outside the measurement, since the read takes the bytes by value.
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

bench_main!(bench_library);
