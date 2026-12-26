//! Cost of building, reading and writing an INI file in the engine's `save_as` layout, at the size of a decompiled
//! outdoor level's text part.

use std::hint::black_box;

use xrf_bench::{BatchSize, Criterion, Throughput, bench_main};
use xrf_ini::{IniFile, IniFormat, IniSection};

/// Object count of the part, each one an `[object_N]` section.
const OBJECTS: usize = 20_000;

/// Fields of an object's section, about as many as a spawn point has.
const FIELDS: usize = 12;

/// Writes the section of object `index`, with fields like a spawn point's.
fn write_object(file: &mut IniFile, index: usize) {
  let section: &mut IniSection = file.section_mut(&format!("object_{index}"));

  for field in 0..FIELDS {
    section.set(
      format!("property_{field:02}"),
      format!("{}.{:03}", index % 977, field * 37),
    );
  }
}

/// Returns a part of [`OBJECTS`] objects after its `[guid]` and `[main]`, as an editable level writes one.
fn part() -> IniFile {
  let mut file: IniFile = IniFile::default();

  file.section_mut("guid").set("guid_g0", "1234567890");
  file.section_mut("main").set("objects_count", OBJECTS.to_string());

  for index in 0..OBJECTS {
    write_object(&mut file, index);
  }

  file
}

fn bench_part(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("part");

  // One sample takes tens of milliseconds, so fewer samples keep the run short.
  let format: IniFormat = IniFormat::XRAY_SAVE_AS;
  let file: IniFile = part();
  let bytes: Vec<u8> = file.write_to_bytes_as(&format).expect("writes");
  let read: IniFile = IniFile::read_from_bytes_as(&bytes, &format).expect("reads");

  assert_eq!(read.write_to_bytes_as(&format).expect("writes back"), bytes);
  assert_eq!(read.get_sections().len(), OBJECTS + 2);

  group.sample_size(10);
  group.throughput(Throughput::Bytes(bytes.len() as u64));
  group.bench_function("read_from_bytes_as", |bencher| {
    bencher.iter(|| black_box(IniFile::read_from_bytes_as(black_box(&bytes), &format).expect("reads")));
  });
  group.bench_function("write_to_bytes_as", |bencher| {
    bencher.iter(|| black_box(black_box(&file).write_to_bytes_as(&format).expect("writes")));
  });

  group.throughput(Throughput::Elements(OBJECTS as u64));
  group.bench_function("build", |bencher| {
    bencher.iter(|| black_box(part()));
  });

  group.throughput(Throughput::Elements(1));
  group.bench_function("section/last", |bencher| {
    let name: String = format!("object_{}", OBJECTS - 1);

    bencher.iter(|| black_box(black_box(&read).get_section(black_box(&name))));
  });
  group.bench_function("section_mut/new", |bencher| {
    bencher.iter_batched(
      || read.clone(),
      |mut file| {
        file.section_mut("object_new").set("key", "value");
        file
      },
      BatchSize::LargeInput,
    );
  });

  group.finish();
}

bench_main!(bench_part);
