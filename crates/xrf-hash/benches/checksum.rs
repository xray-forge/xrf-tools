//! What a CRC-32 costs over an archive's entry, whole and streamed, and an FNV-1a over a name and a description.

use std::hint::black_box;

use xrf_bench::{BenchmarkId, Criterion, Throughput, bench_main};
use xrf_hash::{Crc32, Crc32Hasher, Fnv1a};

/// An archive's entry: a texture of middling size.
const ENTRY: usize = 1024 * 1024;

/// What an entry is streamed in as it is unpacked.
const PIECE: usize = 64 * 1024;

/// A name a domain is told apart by, and a wire description hashed whole.
const NAMES: [usize; 2] = [24, 4096];

fn create_content(length: usize) -> Vec<u8> {
  (0..length).map(|index| (index * 31 % 251) as u8).collect()
}

fn bench_crc32(criterion: &mut Criterion) {
  let entry: Vec<u8> = create_content(ENTRY);
  let stream = |entry: &[u8]| -> u32 {
    let mut hasher: Crc32Hasher = Crc32Hasher::new();

    for piece in entry.chunks(PIECE) {
      hasher.update(piece);
    }

    hasher.finalize()
  };

  assert_eq!(stream(&entry), Crc32::of(&entry), "streamed as whole");

  let mut group = criterion.benchmark_group("crc32");

  group.throughput(Throughput::Bytes(ENTRY as u64));
  group.bench_function("of", |bencher| {
    bencher.iter(|| black_box(Crc32::of(black_box(&entry))));
  });
  group.bench_function("streamed", |bencher| {
    bencher.iter(|| black_box(stream(black_box(&entry))));
  });
  group.finish();
}

fn bench_fnv1a(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("fnv1a");

  for length in NAMES {
    let name: Vec<u8> = create_content(length);

    assert_ne!(Fnv1a::of(&name), Fnv1a::of(&name[..length - 1]), "the last byte counts");

    group.throughput(Throughput::Bytes(length as u64));
    group.bench_function(BenchmarkId::new("of", length), |bencher| {
      bencher.iter(|| black_box(Fnv1a::of(black_box(&name))));
    });
  }

  group.finish();
}

bench_main!(bench_crc32, bench_fnv1a);
