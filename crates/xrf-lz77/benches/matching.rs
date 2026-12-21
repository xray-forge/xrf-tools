//! What the codecs' shared match work costs: walking the chains of a config's text as an encoder does, comparing a
//! candidate, and copying a match as a decoder does, at the distances runs, records and repeated text lie at.

use std::hint::black_box;

use xrf_bench::{BenchCalls, Criterion, SyntheticConfig, Throughput, bench_main};
use xrf_lz77::{MatchBytes, MatchChains};

/// Sections of the config, which bring it to about 250 KB, the size of an archive block.
const SECTION_COUNT: usize = 512;

/// Candidates an encoder tries at each position, as LZO and LZ4 do.
const CANDIDATES_MAX: usize = 32;

/// Copies made over one buffer, back to back as a decoder makes them.
const COPY_COUNT: usize = 2_048;

/// Walks up to [`CANDIDATES_MAX`] candidates of every position of `source`, inserting each after, and returns how many
/// were walked.
fn walk_chains(chains: &mut MatchChains<{ 1 << 16 }>, source: &[u8]) -> usize {
  let mut walked: usize = 0;

  chains.start(source);

  for position in 0..source.len() {
    walked += chains.candidates(source, position).take(CANDIDATES_MAX).count();
    chains.insert(source, position);
  }

  walked
}

/// Copies [`COPY_COUNT`] matches of `length` bytes from `distance` back, one after another, into `buffer`.
fn copy_matches(buffer: &mut [u8], distance: usize, length: usize) {
  for index in 0..COPY_COUNT {
    let to: usize = distance + index * length;

    MatchBytes::copy(buffer, to - distance, to, length);
  }
}

fn bench_chains(criterion: &mut Criterion) {
  let source: Vec<u8> = SyntheticConfig::render(SECTION_COUNT).into_bytes();
  let mut chains: MatchChains<{ 1 << 16 }> = MatchChains::new();

  assert!(
    walk_chains(&mut chains, &source) > source.len(),
    "repeated text has candidates"
  );

  let mut group = criterion.benchmark_group("chains");

  group.sample_size(20);
  group.throughput(Throughput::Bytes(source.len() as u64));
  group.bench_function("walk/config", |bencher| {
    bencher.iter(|| black_box(walk_chains(&mut chains, black_box(&source))));
  });
  group.finish();
}

fn bench_common_prefix(criterion: &mut Criterion) {
  let source: Vec<u8> = (0..1_024u32).map(|index| (index * 7 + index / 13) as u8).collect();
  let mut group = criterion.benchmark_group("common_prefix");

  for shared in [4, 24, 200] {
    let mut other: Vec<u8> = source.clone();

    other[shared] ^= 0x80;

    let pairs: Vec<(&[u8], &[u8])> = (0..256).map(|_| (&source[..], &other[..])).collect();

    assert_eq!(MatchBytes::common_prefix(&source, &other), shared);

    group.throughput(Throughput::Elements(pairs.len() as u64));
    group.bench_function(format!("shared/{shared}"), |bencher| {
      bencher.iter(|| BenchCalls::run_each(&pairs, |(first, second)| MatchBytes::common_prefix(first, second)));
    });
  }

  group.finish();
}

fn bench_copy(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("copy");

  for (distance, length) in [(1, 18), (1, 130), (4, 18), (8, 18), (16, 18), (64, 130)] {
    let mut buffer: Vec<u8> = (0..distance as u8).collect();

    buffer.resize(distance + COPY_COUNT * length + 16, 0xff);
    copy_matches(&mut buffer, distance, length);
    assert!(
      buffer[..distance + COPY_COUNT * length]
        .iter()
        .enumerate()
        .all(|(index, &byte)| usize::from(byte) == index % distance),
      "every copy repeats the bytes {distance} back"
    );

    group.throughput(Throughput::Bytes((COPY_COUNT * length) as u64));
    group.bench_function(format!("distance/{distance}/length/{length}"), |bencher| {
      bencher.iter(|| copy_matches(black_box(&mut buffer), distance, length));
    });
  }

  group.finish();
}

bench_main!(bench_chains, bench_common_prefix, bench_copy);
