//! What a binary format pays before it trusts a count, for a content GUID, and for a positional read.

use std::fs::File;
use std::hint::black_box;
use std::io::Write;

use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use xrf_test_utils::GeneratedResources;
use xrf_utils::{ContentGuid, narrow_format_size, new_bounded_vec, new_declared_vec, read_exact_at};

/// Buffer sizes for the allocation shapes: a texture's level, a level's geometry, a large archive entry.
const BUFFER_SIZES: [usize; 3] = [64 * 1024, 4 * 1024 * 1024, 64 * 1024 * 1024];

/// Items per iteration in the per-call shapes.
const ITEMS: usize = 4096;

fn bench_capacity(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("capacity");

  for size in BUFFER_SIZES {
    group.throughput(Throughput::Bytes(size as u64));
    group.bench_with_input(BenchmarkId::new("new_declared_vec", size), &size, |bencher, size| {
      bencher.iter(|| black_box(new_declared_vec(black_box(*size), "bench buffer").expect("allocates")));
    });
    // Reserved and then filled, as a reader fills a bounded vector record by record.
    group.bench_with_input(BenchmarkId::new("new_bounded_vec", size), &size, |bencher, size| {
      bencher.iter(|| {
        let mut buffer: Vec<u8> =
          new_bounded_vec(black_box(*size as u64), *size as u64, 1, "bench buffer").expect("allocates");

        buffer.extend(std::iter::repeat_n(0xAB, *size));
        black_box(buffer)
      });
    });
  }

  let lengths: Vec<usize> = (0..ITEMS).map(|index| index * 13).collect();

  group.throughput(Throughput::Elements(ITEMS as u64));
  group.bench_function("narrow_format_size", |bencher| {
    bencher.iter(|| {
      lengths
        .iter()
        .map(|length| u64::from(narrow_format_size::<u32>(black_box(*length), "bench length").expect("fits")))
        .sum::<u64>()
    });
  });

  group.finish();
}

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

criterion_group!(benches, bench_capacity, bench_content_guid, bench_positional_read);
criterion_main!(benches);
