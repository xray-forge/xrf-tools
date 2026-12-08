//! What opening a volume set, reading its entries back and packing a payload cost, over volumes written here.
//!
//! The set is synthetic so the figures follow the crate rather than one installation: four volumes of
//! [`ENTRY_COUNT`] entries and a patch volume that overrides [`PATCHED_COUNT`] of their names, as a mod's patch does.
//! Configs are stored LZO-compressed and textures as they are, so a read measures decompression and checksumming in one
//! case and the plain copy in the other. Every [`ALIAS_STRIDE`]th entry shares the payload of the one before it, the
//! way a packer aliases identical files.
//!
//! The volumes sit in the page cache after the first round, so the figures are the parse, the merge and the codecs, not
//! the disk. Copying an entry into a file ([`ArchiveOpenVolumes::write_contents`]) is the destination filesystem's cost
//! and is left to `xrf-pack`'s unpack bench.

use std::fs;
use std::hint::black_box;
use std::path::{Path, PathBuf};
use std::time::Duration;

use criterion::{BenchmarkId, Criterion, criterion_group, criterion_main};
use xrf_archive::{
  ArchiveCompressor, ArchiveFileDescriptor, ArchiveOpenVolumes, ArchiveProject, ArchiveSharedPayload,
  CHUNK_ID_COMPRESSED_MASK, CHUNK_ID_DATA, CHUNK_ID_FILE_DESCRIPTORS, CHUNK_ID_METADATA, DESCRIPTOR_ROW_FIELDS_SIZE,
};
use xrf_chunk::XrayWrite;
use xrf_lzhuf::LzhufEncoder;
use xrf_testing::GeneratedResources;

/// Volumes of the base set, before the patch.
const VOLUME_COUNT: usize = 4;

/// Entries per base volume, about what one of a release's `configs.db*` volumes holds.
const ENTRY_COUNT: usize = 4096;

/// Names of the base set the patch volume carries again, each shadowing its first copy.
const PATCHED_COUNT: usize = 512;

/// Every this many entries, one shares the payload of the entry written before it.
const ALIAS_STRIDE: usize = 16;

/// Directories entries spread over, each recorded as its own row the way a packer records them.
const DIRECTORY_COUNT: usize = 32;

/// How a volume stores its name table, which decides the path the reader takes through it.
#[derive(Clone, Copy)]
enum TableLayout {
  /// Plain rows behind a metadata chunk.
  Stored,
  /// LZH-compressed rows behind a metadata chunk, as xrCompress writes a volume.
  Compressed,
  /// LZH-compressed rows with no metadata chunk, which the reader first tries under each release's cipher.
  CompressedWithoutMetadata,
}

impl TableLayout {
  const ALL: [Self; 3] = [Self::Stored, Self::Compressed, Self::CompressedWithoutMetadata];

  fn label(self) -> &'static str {
    match self {
      Self::Stored => "table_stored",
      Self::Compressed => "table_compressed",
      Self::CompressedWithoutMetadata => "table_compressed_no_metadata",
    }
  }
}

/// Which payloads a read case walks.
#[derive(Clone, Copy)]
enum PayloadKind {
  /// Textures, stored as they are.
  Stored,
  /// Configs, stored LZO-compressed.
  Compressed,
}

impl PayloadKind {
  const ALL: [Self; 2] = [Self::Stored, Self::Compressed];

  fn label(self) -> &'static str {
    match self {
      Self::Stored => "stored",
      Self::Compressed => "compressed",
    }
  }

  fn holds(self, entry: &ArchiveFileDescriptor) -> bool {
    !entry.is_directory && entry.is_compressed() == matches!(self, Self::Compressed)
  }
}

/// Where a written payload sits and how a row describes it.
#[derive(Clone, Copy, Default)]
struct StoredPayload {
  offset: u32,
  size_compressed: u32,
  size_real: u32,
  crc: u32,
}

/// One entry to write: its authored name and unpacked bytes, or none for a directory row.
struct SourceEntry {
  name: String,
  contents: Option<Vec<u8>>,
  kind: PayloadKind,
}

/// A config's text, distinct per entry so the compressor sees realistic repetition rather than one block.
fn config_text(index: usize) -> Vec<u8> {
  let mut text: String = format!("[section_{index}]:base_{}\r\n", index % 8);

  for field in 0..24 {
    text.push_str(&format!(
      "field_{field:02} = value_{index}_{field}, {}\r\n",
      field * index % 97
    ));
  }

  text.into_bytes()
}

/// A texture's bytes, which the packer stores as they are.
fn texture_bytes(index: usize) -> Vec<u8> {
  (0..1024).map(|byte| ((byte * 31 + index * 7) % 251) as u8).collect()
}

/// The entries of one volume: its directory rows, then `count` files numbered from `first`.
fn source_entries(first: usize, count: usize) -> Vec<SourceEntry> {
  let mut entries: Vec<SourceEntry> = (0..DIRECTORY_COUNT)
    .map(|directory| SourceEntry {
      name: format!("configs\\misc\\group_{directory:02}\\"),
      contents: None,
      kind: PayloadKind::Stored,
    })
    .collect();

  for index in first..first + count {
    let directory: usize = index % DIRECTORY_COUNT;
    // Configs and textures alternate, so each volume holds as many of one as of the other.
    entries.push(if index % 2 == 0 {
      SourceEntry {
        name: format!("configs\\misc\\group_{directory:02}\\entry_{index:05}.ltx"),
        contents: Some(config_text(index)),
        kind: PayloadKind::Compressed,
      }
    } else {
      SourceEntry {
        name: format!("configs\\misc\\group_{directory:02}\\entry_{index:05}.dds"),
        contents: Some(texture_bytes(index)),
        kind: PayloadKind::Stored,
      }
    });
  }

  entries
}

/// Writes one volume: the metadata chunk the layout calls for, the payloads, then the name table.
fn write_volume(path: &Path, entries: &[SourceEntry], layout: TableLayout) {
  let mut compressor: ArchiveCompressor = ArchiveCompressor::new();
  let mut volume: Vec<u8> = Vec::new();

  if !matches!(layout, TableLayout::CompressedWithoutMetadata) {
    let metadata: &[u8] = b"[header]\r\nauto_load = true\r\nentry_point = gamedata\r\n";

    volume.write_u32(CHUNK_ID_METADATA).expect("chunk id");
    volume.write_u32(metadata.len() as u32).expect("chunk size");
    volume.extend_from_slice(metadata);
  }

  let data_header: usize = volume.len();

  volume.write_u32(CHUNK_ID_DATA).expect("chunk id");
  volume.write_u32(0).expect("chunk size, patched below");

  let mut table: Vec<u8> = Vec::new();
  let mut previous: Option<StoredPayload> = None;

  for (index, entry) in entries.iter().enumerate() {
    let payload: StoredPayload = match (&entry.contents, previous) {
      (None, _) => StoredPayload::default(),
      (Some(_), Some(previous)) if index % ALIAS_STRIDE == 0 => previous,
      (Some(contents), _) => {
        let stored: Vec<u8> = if matches!(entry.kind, PayloadKind::Compressed) {
          compressor.compress(contents, &entry.name).expect("a config compresses")
        } else {
          contents.clone()
        };
        let payload: StoredPayload = StoredPayload {
          offset: volume.len() as u32,
          size_compressed: stored.len() as u32,
          size_real: contents.len() as u32,
          crc: ArchiveFileDescriptor::crc_of(contents),
        };

        volume.extend_from_slice(&stored);
        previous = Some(payload);

        payload
      }
    };

    table
      .write_u16(DESCRIPTOR_ROW_FIELDS_SIZE + entry.name.len() as u16)
      .expect("header size");
    table.write_u32(payload.size_real).expect("size real");
    table.write_u32(payload.size_compressed).expect("size compressed");
    table.write_u32(payload.crc).expect("crc");
    table.extend_from_slice(entry.name.as_bytes());
    table.write_u32(payload.offset).expect("offset");
  }

  let data_size: u32 = (volume.len() - data_header - 8) as u32;

  volume[data_header + 4..data_header + 8].copy_from_slice(&data_size.to_le_bytes());

  match layout {
    TableLayout::Stored => {
      volume.write_u32(CHUNK_ID_FILE_DESCRIPTORS).expect("chunk id");
      volume.write_u32(table.len() as u32).expect("chunk size");
      volume.extend_from_slice(&table);
    }
    TableLayout::Compressed | TableLayout::CompressedWithoutMetadata => {
      let compressed: Vec<u8> = LzhufEncoder::compress(&table).expect("a name table compresses");

      volume
        .write_u32(CHUNK_ID_COMPRESSED_MASK | CHUNK_ID_FILE_DESCRIPTORS)
        .expect("chunk id");
      volume.write_u32(compressed.len() as u32).expect("chunk size");
      volume.extend_from_slice(&compressed);
    }
  }

  fs::write(path, volume).expect("a volume can be written");
}

/// Writes the base volumes and the patch under a fresh directory for `layout`, and returns it.
fn create_volume_set(layout: TableLayout) -> PathBuf {
  let root: PathBuf =
    GeneratedResources::create_dir(&format!("bench/archive/{}", layout.label())).expect("a set can be replaced");

  for volume in 0..VOLUME_COUNT {
    write_volume(
      &root.join(format!("configs.db{volume}")),
      &source_entries(volume * ENTRY_COUNT, ENTRY_COUNT),
      layout,
    );
  }

  // Names from the middle of the first volume, merged last, as a patch volume is.
  write_volume(
    &root.join("patches.db0"),
    &source_entries(ENTRY_COUNT / 2, PATCHED_COUNT),
    layout,
  );

  root
}

fn bench_open(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("archive/open");

  for layout in TableLayout::ALL {
    let root: PathBuf = create_volume_set(layout);
    let project: ArchiveProject = ArchiveProject::new(&root).expect("a synthetic set opens");

    assert_eq!(project.archives.len(), VOLUME_COUNT + 1);
    assert_eq!(project.count_files(), VOLUME_COUNT * ENTRY_COUNT);
    assert_eq!(project.shadowed.len(), PATCHED_COUNT);

    group.bench_function(BenchmarkId::from_parameter(layout.label()), |bencher| {
      bencher.iter(|| ArchiveProject::new(black_box(&root)).expect("a synthetic set opens"));
    });
  }

  group.finish();
}

fn bench_read(criterion: &mut Criterion) {
  let root: PathBuf = create_volume_set(TableLayout::Compressed);
  let project: ArchiveProject = ArchiveProject::new(&root).expect("a synthetic set opens");
  let volumes: ArchiveOpenVolumes<'_> = project.open_volumes().expect("the set's volumes open");
  let mut group = criterion.benchmark_group("archive/read");

  for kind in PayloadKind::ALL {
    let mut entries: Vec<&ArchiveFileDescriptor> = project.files.values().filter(|entry| kind.holds(entry)).collect();

    entries.sort_unstable_by_key(|entry| (entry.volume, entry.offset));
    entries.truncate(ENTRY_COUNT / 2);

    let bytes: usize = entries
      .iter()
      .map(|entry| volumes.read_bytes(entry).expect("an entry reads").len())
      .sum();

    assert!(bytes > 0);

    group.bench_function(BenchmarkId::from_parameter(kind.label()), |bencher| {
      bencher.iter(|| {
        for entry in &entries {
          black_box(volumes.read_bytes(black_box(entry)).expect("an entry reads"));
        }
      });
    });
  }

  group.finish();
}

fn bench_compress(criterion: &mut Criterion) {
  let configs: Vec<Vec<u8>> = (0..ENTRY_COUNT / 2).map(config_text).collect();
  let mut compressor: ArchiveCompressor = ArchiveCompressor::new();

  criterion.bench_function("archive/compress/configs", |bencher| {
    bencher.iter(|| {
      for contents in &configs {
        black_box(
          compressor
            .compress(black_box(contents), "configs\\entry.ltx")
            .expect("a config compresses"),
        );
      }
    });
  });
}

fn bench_shared_payloads(criterion: &mut Criterion) {
  let project: ArchiveProject =
    ArchiveProject::new(create_volume_set(TableLayout::Stored)).expect("a synthetic set opens");
  let payloads: Vec<ArchiveSharedPayload> = project.list_shared_payloads();

  assert!(!payloads.is_empty());

  criterion.bench_function("archive/shared_payloads", |bencher| {
    bencher.iter(|| black_box(&project).list_shared_payloads());
  });
}

fn configure() -> Criterion {
  Criterion::default()
    .warm_up_time(Duration::from_secs(1))
    .measurement_time(Duration::from_secs(3))
}

criterion_group! {
  name = benches;
  config = configure();
  targets = bench_open, bench_read, bench_compress, bench_shared_payloads
}
criterion_main!(benches);
