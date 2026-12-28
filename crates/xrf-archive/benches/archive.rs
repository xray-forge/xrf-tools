//! Cost of opening a volume set, reading its entries and packing a payload.
//!
//! The set is synthetic: four volumes of [`ENTRY_COUNT`] entries and a patch volume that overrides [`PATCHED_COUNT`] of
//! their names. Configs are LZO-compressed and textures raw, so reads cover both decompression and the plain copy.
//! Every [`ALIAS_STRIDE`]th entry shares the payload of the one before it.
//!
//! After the first round the volumes sit in the page cache, so disk time is not measured.
//! [`ArchiveOpenVolumes::write_verified`] is measured by the unpack bench of `xrf-archive-pack`.

use std::hint::black_box;
use std::path::{Path, PathBuf};

use xray_archive::{ArchiveCompressor, DbPayload, DbPayloadLocation, DbVolumeWriter};
use xrf_archive::{ArchiveFileDescriptor, ArchiveOpenVolumes, ArchiveProject, ArchiveSharedPayload};
use xrf_bench::{BenchmarkId, Criterion, bench_main};
use xrf_testing::GeneratedResources;

/// Volumes of the base set, before the patch.
const VOLUME_COUNT: usize = 4;

/// Entries per base volume, about as many as one released `configs.db*` volume holds.
const ENTRY_COUNT: usize = 4096;

/// Names of the base set that the patch volume overrides.
const PATCHED_COUNT: usize = 512;

/// One entry in this many shares the payload of the entry before it.
const ALIAS_STRIDE: usize = 16;

/// Directories the entries are spread over, each with its own row.
const DIRECTORY_COUNT: usize = 32;

/// Storage of a volume's name table.
#[derive(Clone, Copy)]
enum TableLayout {
  /// Plain rows, as in a volume without a metadata chunk.
  Stored,
  /// LZH-compressed rows after a metadata chunk, as xrCompress writes them.
  Compressed,
}

impl TableLayout {
  const ALL: [Self; 2] = [Self::Stored, Self::Compressed];

  fn label(self) -> &'static str {
    match self {
      Self::Stored => "table_stored",
      Self::Compressed => "table_compressed",
    }
  }

  /// Returns the header of a volume with this layout; the writer compresses the table only when there is one.
  fn header(self) -> Option<&'static str> {
    match self {
      Self::Stored => None,
      Self::Compressed => Some("[header]\r\nauto_load = true\r\nentry_point = gamedata\r\n"),
    }
  }
}

/// Payloads a read case covers.
#[derive(Clone, Copy)]
enum PayloadKind {
  /// Textures, stored raw.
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

/// Entry to write: its authored name and unpacked bytes, or none for a directory row.
struct SourceEntry {
  name: String,
  contents: Option<Vec<u8>>,
  kind: PayloadKind,
}

/// Returns the text of a config, distinct per entry so its repetition is realistic.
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

/// Returns the bytes of a texture.
fn texture_bytes(index: usize) -> Vec<u8> {
  (0..1024).map(|byte| ((byte * 31 + index * 7) % 251) as u8).collect()
}

/// Returns the entries of one volume: its directory rows, then `count` files numbered from `first`.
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
    // Configs and textures alternate, so each volume holds as many of both.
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

/// Writes one volume: its directory rows and payloads, then the name table.
fn write_volume(path: &Path, entries: &[SourceEntry], layout: TableLayout) {
  let mut compressor: ArchiveCompressor = ArchiveCompressor::new();
  let mut writer: DbVolumeWriter = DbVolumeWriter::create(path, layout.header()).expect("a volume can be created");
  let mut previous: Option<DbPayloadLocation> = None;

  for (index, entry) in entries.iter().enumerate() {
    match (&entry.contents, previous) {
      (None, _) => writer.write_directory(&entry.name).expect("a directory row"),
      (Some(_), Some(previous)) if index % ALIAS_STRIDE == 0 => {
        writer.write_alias(&entry.name, &previous).expect("an alias row");
      }
      (Some(contents), _) => {
        let stored: Vec<u8> = if matches!(entry.kind, PayloadKind::Compressed) {
          compressor.compress(contents)
        } else {
          contents.clone()
        };
        let payload: DbPayload<'_> = DbPayload {
          stored: &stored,
          size_real: contents.len() as u32,
          crc: ArchiveFileDescriptor::crc_of(contents),
        };

        previous = Some(writer.write_entry(&entry.name, &payload).expect("an entry"));
      }
    }
  }

  writer.finish().expect("a volume can be finished");
}

/// Writes the base volumes and the patch into a fresh directory for `layout`, and returns the directory.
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

  // Names from the middle of the first volume, merged last as a patch volume is.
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

    assert_eq!(project.list_archives().len(), VOLUME_COUNT + 1);
    assert_eq!(project.count_files(), VOLUME_COUNT * ENTRY_COUNT);
    assert_eq!(project.list_shadowed().len(), PATCHED_COUNT);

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
    let mut entries: Vec<&ArchiveFileDescriptor> = project.list_files().filter(|entry| kind.holds(entry)).collect();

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
        black_box(compressor.compress(black_box(contents)));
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

bench_main!(bench_open, bench_read, bench_compress, bench_shared_payloads);
