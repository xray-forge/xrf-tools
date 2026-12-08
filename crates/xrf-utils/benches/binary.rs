//! What a positional read costs, as workers read an archive's entries through one handle.

use std::fs::File;
use std::hint::black_box;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use xrf_test_utils::GeneratedResources;
use xrf_utils::read_exact_at;

/// Pages per iteration.
const ITEMS: usize = 4096;

fn bench_positional_read(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("positional_read");
  let page: usize = 4096;
  let path: String = GeneratedResources::sample_name(file!(), "volume.bin");
  let content: Vec<u8> = (0..ITEMS * page).map(|index| (index % 251) as u8).collect();

  GeneratedResources::write(&path, &content).expect("a written volume");

  let file: File = GeneratedResources::open(&path).expect("the volume");
  let mut buffer: Vec<u8> = vec![0; page];

  read_exact_at(&file, &mut buffer, page as u64).expect("reads");
  assert_eq!(buffer, content[page..2 * page]);

  // Every page of a file the page cache holds, out of order, as workers read an archive's entries.
  group.throughput(Throughput::Bytes((ITEMS * page) as u64));
  group.bench_function("read_exact_at", |bencher| {
    bencher.iter(|| {
      for index in 0..ITEMS {
        let offset: u64 = ((index * 7919) % ITEMS * page) as u64;

        read_exact_at(&file, &mut buffer, black_box(offset)).expect("reads");
      }

      black_box(buffer[0])
    });
  });

  group.finish();
}

criterion_group!(benches, bench_positional_read);
criterion_main!(benches);
