//! What a preview picture costs to decode and encode, and the SDK's other thumbnails to read, once per file a library
//! view or the CLI opens.

use std::hint::black_box;

use criterion::{BatchSize, Criterion, Throughput, criterion_group, criterion_main};
use image::{Rgba, RgbaImage};
use xrf_thm::{ThmObjectFile, ThmSoundFile, ThmThumbnailChunk};

/// A preview with the gradients and flat areas a rendered object has, so LZHUF meets both runs and noise.
fn preview() -> RgbaImage {
  let size: u32 = ThmThumbnailChunk::SIZE;

  RgbaImage::from_fn(size, size, |x, y| {
    if (x / 16 + y / 16) % 3 == 0 {
      Rgba([40, 40, 40, 255])
    } else {
      Rgba([(x * 2) as u8, (y * 2) as u8, ((x ^ y) & 0xff) as u8, 255])
    }
  })
}

fn bench_preview(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("preview");
  let picture: RgbaImage = preview();
  let thumbnail: ThmThumbnailChunk = ThmThumbnailChunk::encode(&picture).expect("encodes");

  assert_eq!(thumbnail.decode().expect("decodes"), picture);

  group.throughput(Throughput::Elements(1));
  group.bench_function("decode", |bencher| {
    bencher.iter(|| black_box(black_box(&thumbnail).decode().expect("decodes")));
  });
  group.bench_function("encode", |bencher| {
    bencher.iter(|| black_box(ThmThumbnailChunk::encode(black_box(&picture)).expect("encodes")));
  });

  group.finish();
}

fn bench_other_kinds(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("other_kinds");
  let object: Vec<u8> = ThmObjectFile {
    thumbnail: ThmThumbnailChunk::encode(&preview()).expect("encodes"),
    face_count: 1200,
    vertex_count: 800,
    extra: Vec::new(),
    trailing: Vec::new(),
  }
  .write_to_bytes()
  .expect("writes");
  let sound: Vec<u8> = ThmSoundFile::new_sound().write_to_bytes().expect("writes");

  assert_eq!(
    ThmObjectFile::read_from_bytes(object.clone())
      .expect("reads")
      .face_count,
    1200
  );
  assert_eq!(
    ThmSoundFile::read_from_bytes(sound.clone()).expect("reads"),
    ThmSoundFile::new_sound()
  );

  group.throughput(Throughput::Elements(1));
  group.bench_function("read_object", |bencher| {
    bencher.iter_batched(
      || object.clone(),
      |bytes| black_box(ThmObjectFile::read_from_bytes(bytes).expect("reads")),
      BatchSize::SmallInput,
    );
  });
  group.bench_function("read_sound", |bencher| {
    bencher.iter_batched(
      || sound.clone(),
      |bytes| black_box(ThmSoundFile::read_from_bytes(bytes).expect("reads")),
      BatchSize::SmallInput,
    );
  });

  group.finish();
}

criterion_group!(benches, bench_preview, bench_other_kinds);
criterion_main!(benches);
