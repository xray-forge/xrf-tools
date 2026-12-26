//! Cost of content keys over small, large and multi-part input, of a streamed GUID, and of formatting a digest.

use std::hint::black_box;
use std::io::Write;

use xrf_bench::{BenchmarkId, Criterion, Throughput, bench_main};
use xrf_hash::{ContentGuid, ContentKey, DigestHex};

/// Size of a built level's AI map or spawn.
const BUILT: usize = 16 * 1024 * 1024;

/// Sizes of keyed content: another key or a revision, a config, and a texture.
const KEYED: [usize; 3] = [16, 4 * 1024, 1024 * 1024];

/// Sizes of the pieces a GUID is fed in: one number, and a chunk writer's record.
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

  // Parts that name derived data: a revision, its source's key and its settings.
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
