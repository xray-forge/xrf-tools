//! What a texture descriptor costs to read, write, detect and edit, once per `.thm` a survey or build reads.

use std::hint::black_box;

use criterion::{BatchSize, Criterion, Throughput, criterion_group, criterion_main};
use xrf_thm::{ThmBumpChunk, ThmBumpMode, ThmFile, ThmKind, ThmTextureEdit};

/// A descriptor as the corpus holds one: every chunk at the SDK's defaults, 138 bytes, which is the size of almost all
/// of the shipped descriptors.
fn shipped() -> ThmFile {
  ThmFile::new_texture()
}

/// A descriptor naming its bump and detail, as a weapon or a terrain texture does.
fn named() -> ThmFile {
  let mut file: ThmFile = ThmFile::new_texture();

  file.bump = Some(ThmBumpChunk {
    mode: ThmBumpMode::Use,
    name: String::from("wpn\\wpn_ak74_bump"),
    ..ThmBumpChunk::default()
  });
  file.detail.as_mut().expect("detail chunk").name = String::from("detail\\detail_grnd_earth");

  file
}

fn bench_descriptor(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("descriptor");

  group.throughput(Throughput::Elements(1));

  for (name, file) in [("shipped", shipped()), ("named", named())] {
    let bytes: Vec<u8> = file.write_to_bytes().expect("writes");

    assert_eq!(ThmFile::read_from_bytes(bytes.clone()).expect("reads"), file);

    group.bench_function(format!("read_from_bytes/{name}"), |bencher| {
      bencher.iter_batched(
        || bytes.clone(),
        |bytes| black_box(ThmFile::read_from_bytes(bytes).expect("reads")),
        BatchSize::SmallInput,
      );
    });
    group.bench_function(format!("write_to_bytes/{name}"), |bencher| {
      bencher.iter(|| black_box(black_box(&file).write_to_bytes().expect("writes")));
    });
  }

  let bytes: Vec<u8> = shipped().write_to_bytes().expect("writes");

  assert_eq!(ThmKind::detect(bytes.clone()).expect("detects"), Some(ThmKind::Texture));
  assert_eq!(bytes.len(), 138);

  group.bench_function("detect", |bencher| {
    bencher.iter_batched(
      || bytes.clone(),
      |bytes| black_box(ThmKind::detect(bytes).expect("detects")),
      BatchSize::SmallInput,
    );
  });

  let edit: ThmTextureEdit = ThmTextureEdit {
    bump_mode: Some(ThmBumpMode::Use),
    bump_name: Some(String::from("wpn\\wpn_ak74_bump")),
    ..ThmTextureEdit::default()
  };
  let edited: Vec<u8> = edit.rewrite(&bytes).expect("rewrites").expect("gives the file back");

  assert_eq!(
    ThmFile::read_from_bytes(edited).expect("reads").used_bump_name(),
    Some("wpn\\wpn_ak74_bump")
  );

  group.bench_function("rewrite", |bencher| {
    bencher.iter(|| black_box(edit.rewrite(black_box(&bytes)).expect("rewrites")));
  });

  group.finish();
}

criterion_group!(benches, bench_descriptor);
criterion_main!(benches);
