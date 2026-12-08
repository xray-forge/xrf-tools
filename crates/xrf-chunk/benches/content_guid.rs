//! What deriving a content GUID costs, whole and streamed as a chunk writer streams it.

use std::hint::black_box;
use std::io::Write;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use xrf_chunk::ContentGuid;

fn bench_content_guid(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("content_guid");
  // A built level's AI map or spawn, the content a GUID is derived from.
  let content: Vec<u8> = (0..16 * 1024 * 1024)
    .map(|index: u32| (index * 31 % 251) as u8)
    .collect();

  assert_eq!(ContentGuid::of(&content), {
    let mut streamed: ContentGuid = ContentGuid::new();

    streamed.write_all(&content).expect("hashes");
    streamed.finish()
  });

  group.throughput(Throughput::Bytes(content.len() as u64));
  group.bench_function("of", |bencher| {
    bencher.iter(|| black_box(ContentGuid::of(black_box(&content))));
  });
  // Written through `Write` in record-sized pieces, as a chunk writer streams into it.
  group.bench_function("written", |bencher| {
    bencher.iter(|| {
      let mut guid: ContentGuid = ContentGuid::new();

      for piece in content.chunks(64) {
        guid.write_all(black_box(piece)).expect("hashes");
      }

      black_box(guid.finish())
    });
  });

  group.finish();
}

criterion_group!(benches, bench_content_guid);
criterion_main!(benches);
