//! What naming content costs: a key of small and large inputs, one of several parts, a GUID streamed as writers stream
//! it, and a digest written out as text.

use std::hint::black_box;
use std::io::Write;

use xrf_bench::{BenchmarkId, Criterion, Throughput, bench_main};
use xrf_hash::{ContentGuid, ContentKey, DigestHex};

/// A built level's AI map or spawn, the content a GUID is derived from.
const BUILT: usize = 16 * 1024 * 1024;

/// What is keyed: another key or a revision, a config, and a texture.
const KEYED: [usize; 3] = [16, 4 * 1024, 1024 * 1024];

/// The pieces a GUID is fed in: a number at a time, as the names of a graph's nodes are, and a chunk writer's record.
const PIECES: [usize; 2] = [4, 64];

fn create_content(length: usize) -> Vec<u8> {
  (0..length).map(|index| (index * 31 % 251) as u8).collect()
}

fn bench_content_key(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("content_key");

  for length in KEYED {
    let content: Vec<u8> = create_content(length);

    assert_ne!(
      ContentKey::of(&content),
      ContentKey::of(&content[..length - 1]),
      "the last byte counts"
    );

    group.throughput(Throughput::Bytes(length as u64));
    group.bench_function(BenchmarkId::new("of", length), |bencher| {
      bencher.iter(|| black_box(ContentKey::of(black_box(&content))));
    });
  }

  // What names derived data: a revision, its source's key and its settings.
  let parts: [&[u8]; 3] = [&[1; 4], &[2; 16], &[3; 40]];

  assert_ne!(ContentKey::of_parts(&parts), ContentKey::of_parts(&parts[..2]));

  group.throughput(Throughput::Elements(parts.len() as u64));
  group.bench_function("of_parts", |bencher| {
    bencher.iter(|| black_box(ContentKey::of_parts(black_box(&parts))));
  });
  group.finish();
}

fn bench_content_guid(criterion: &mut Criterion) {
  let content: Vec<u8> = create_content(BUILT);
  let write = |content: &[u8], piece: usize| -> [u8; 16] {
    let mut guid: ContentGuid = ContentGuid::new();

    for piece in content.chunks(piece) {
      guid.write_all(piece).expect("a hash takes content");
    }

    guid.finish()
  };
  let mut group = criterion.benchmark_group("content_guid");

  group.sample_size(20);
  group.throughput(Throughput::Bytes(BUILT as u64));
  group.bench_function("of", |bencher| {
    bencher.iter(|| black_box(ContentGuid::of(black_box(&content))));
  });

  for piece in PIECES {
    assert_eq!(write(&content, piece), ContentGuid::of(&content), "streamed as whole");

    group.bench_function(BenchmarkId::new("written", piece), |bencher| {
      bencher.iter(|| black_box(write(black_box(&content), piece)));
    });
  }

  group.finish();
}

fn bench_digest_hex(criterion: &mut Criterion) {
  let key: [u8; 16] = ContentKey::of(b"level.cform");

  assert_eq!(DigestHex(&key).to_string().len(), 32);

  criterion.bench_function("digest_hex", |bencher| {
    bencher.iter(|| black_box(DigestHex(black_box(&key)).to_string()));
  });
}

bench_main!(bench_content_key, bench_content_guid, bench_digest_hex);
