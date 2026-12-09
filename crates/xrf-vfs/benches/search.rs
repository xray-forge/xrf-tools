//! What mounting, finding, reading and listing cost through a search, over an archive set and a loose tree written here.
//!
//! The archive set is four volumes of [`ENTRY_COUNT`] stored entries and a patch volume overriding [`PATCHED_COUNT`]
//! of their names, written by hand so the figures follow the VFS and not a packer. The loose tree holds
//! [`LOOSE_COUNT`] configs mounted ahead of the set, as an installation's gamedata is. Everything sits in the page cache
//! after the first round, so a loose read is the open and read calls, not the disk.

use std::fs;
use std::hint::black_box;
use std::path::{Path, PathBuf};
use std::time::Duration;

use criterion::{Criterion, criterion_group, criterion_main};
use xrf_archive::{
  ArchiveFileDescriptor, CHUNK_ID_DATA, CHUNK_ID_FILE_DESCRIPTORS, CHUNK_ID_METADATA, DESCRIPTOR_ROW_FIELDS_SIZE,
};
use xrf_testing::GeneratedResources;
use xrf_vfs::{XrayArchiveSource, XrayAsset, XrayLookupScope, XraySearch, XrayVfs};

/// Volumes of the base set, before the patch.
const VOLUME_COUNT: usize = 4;

/// Entries per base volume.
const ENTRY_COUNT: usize = 4096;

/// Names of the base set the patch volume carries again.
const PATCHED_COUNT: usize = 512;

/// Configs in the loose tree.
const LOOSE_COUNT: usize = 512;

/// Lookups and reads per round, spread over the whole set.
const LOOKUP_COUNT: usize = 512;

/// Bytes of every archived payload, small enough that copying it is not what is measured.
const PAYLOAD_SIZE: usize = 256;

/// The logical path of archived entry `index`.
fn archived_name(index: usize) -> String {
  format!("textures\\group_{:02}\\entry_{index:05}.dds", index % 32)
}

/// The logical path of loose config `index`.
fn loose_name(index: usize) -> String {
  format!("configs\\misc\\loose_{index:04}.ltx")
}

/// Writes one volume of stored entries numbered `first..first + count`, mounted at gamedata.
fn write_volume(path: &Path, first: usize, count: usize) {
  let metadata: &[u8] = b"[header]\r\nauto_load = true\r\nentry_point = gamedata\r\n";
  let mut volume: Vec<u8> = Vec::new();

  volume.extend_from_slice(&CHUNK_ID_METADATA.to_le_bytes());
  volume.extend_from_slice(&(metadata.len() as u32).to_le_bytes());
  volume.extend_from_slice(metadata);

  let data_header: usize = volume.len();

  volume.extend_from_slice(&CHUNK_ID_DATA.to_le_bytes());
  volume.extend_from_slice(&0u32.to_le_bytes());

  let mut table: Vec<u8> = Vec::new();

  for index in first..first + count {
    let payload: Vec<u8> = (0..PAYLOAD_SIZE).map(|byte| ((byte + index) % 251) as u8).collect();
    let name: String = archived_name(index);
    let offset: u32 = volume.len() as u32;

    volume.extend_from_slice(&payload);

    table.extend_from_slice(&(DESCRIPTOR_ROW_FIELDS_SIZE + name.len() as u16).to_le_bytes());
    table.extend_from_slice(&(PAYLOAD_SIZE as u32).to_le_bytes());
    table.extend_from_slice(&(PAYLOAD_SIZE as u32).to_le_bytes());
    table.extend_from_slice(&ArchiveFileDescriptor::crc_of(&payload).to_le_bytes());
    table.extend_from_slice(name.as_bytes());
    table.extend_from_slice(&offset.to_le_bytes());
  }

  let data_size: u32 = (volume.len() - data_header - 8) as u32;

  volume[data_header + 4..data_header + 8].copy_from_slice(&data_size.to_le_bytes());
  volume.extend_from_slice(&CHUNK_ID_FILE_DESCRIPTORS.to_le_bytes());
  volume.extend_from_slice(&(table.len() as u32).to_le_bytes());
  volume.extend_from_slice(&table);

  fs::write(path, volume).expect("a volume can be written");
}

/// Writes the archive set and the loose tree under a fresh root, returning the set's and the tree's directories.
fn create_installation() -> (PathBuf, PathBuf) {
  let root: PathBuf = GeneratedResources::create_dir("bench/vfs/search").expect("a bench root can be replaced");
  let database: PathBuf = root.join("db");
  let gamedata: PathBuf = root.join("gamedata");

  fs::create_dir_all(&database).expect("a volume directory can be created");

  for volume in 0..VOLUME_COUNT {
    write_volume(
      &database.join(format!("textures.db{volume}")),
      volume * ENTRY_COUNT,
      ENTRY_COUNT,
    );
  }

  write_volume(&database.join("patches.db0"), ENTRY_COUNT / 2, PATCHED_COUNT);

  for index in 0..LOOSE_COUNT {
    let path: PathBuf = gamedata.join(loose_name(index).replace('\\', "/"));

    fs::create_dir_all(path.parent().expect("a config has a directory")).expect("a config directory can be created");
    fs::write(path, format!("[section_{index}]\r\nvalue = {index}\r\n")).expect("a config can be written");
  }

  (database, gamedata)
}

/// A search over the loose tree mounted ahead of the archive set.
fn create_search(database: &Path, gamedata: &Path) -> XraySearch {
  let mut vfs: XrayVfs = XrayVfs::new();

  vfs.mount_directory("", gamedata).expect("the loose tree mounts");
  vfs
    .mount(
      "",
      Box::new(XrayArchiveSource::read(database).expect("the archive set opens")),
    )
    .expect("the archive set mounts");

  XraySearch::new(vfs).with_search_path("all", XrayLookupScope::all())
}

fn bench_mount(criterion: &mut Criterion) {
  let (database, gamedata) = create_installation();
  let mut group = criterion.benchmark_group("vfs/mount");

  group.bench_function("archive", |bencher| {
    bencher.iter(|| XrayArchiveSource::read(black_box(&database)).expect("the archive set opens"));
  });
  group.bench_function("directory", |bencher| {
    bencher.iter(|| {
      let mut vfs: XrayVfs = XrayVfs::new();

      vfs
        .mount_directory("", black_box(&gamedata))
        .expect("the loose tree mounts");
      vfs
    });
  });
  group.finish();
}

fn bench_lookups(criterion: &mut Criterion) {
  let (database, gamedata) = create_installation();
  let search: XraySearch = create_search(&database, &gamedata);
  let stride: usize = VOLUME_COUNT * ENTRY_COUNT / LOOKUP_COUNT;
  let archived: Vec<String> = (0..LOOKUP_COUNT).map(|index| archived_name(index * stride)).collect();
  let loose: Vec<String> = (0..LOOKUP_COUNT).map(loose_name).collect();
  let found: Vec<XrayAsset> = archived
    .iter()
    .map(|name| search.find(name).expect("a valid path").expect("an archived entry"))
    .collect();

  assert_eq!(search.list_files().len(), VOLUME_COUNT * ENTRY_COUNT + LOOSE_COUNT);
  assert_eq!(
    search.read(&archived[0]).expect("an archived entry reads").len(),
    PAYLOAD_SIZE
  );

  let mut group = criterion.benchmark_group("vfs/search");

  group.bench_function("find", |bencher| {
    bencher.iter(|| {
      for name in &archived {
        black_box(search.find(black_box(name)).expect("a valid path"));
      }
    });
  });
  group.bench_function("read/archive", |bencher| {
    bencher.iter(|| {
      for name in &archived {
        black_box(search.read(black_box(name)).expect("an archived entry reads"));
      }
    });
  });
  group.bench_function("read_asset/archive", |bencher| {
    bencher.iter(|| {
      for asset in &found {
        black_box(search.read_asset(black_box(asset)).expect("a found asset reads"));
      }
    });
  });
  group.bench_function("read/loose", |bencher| {
    bencher.iter(|| {
      for name in &loose {
        black_box(search.read(black_box(name)).expect("a loose config reads"));
      }
    });
  });
  group.bench_function("list_files", |bencher| {
    bencher.iter(|| black_box(&search).list_files());
  });
  group.bench_function("list_shadowing_entries", |bencher| {
    bencher.iter(|| black_box(&search).list_shadowing_entries());
  });
  group.finish();
}

fn configure() -> Criterion {
  Criterion::default()
    .warm_up_time(Duration::from_secs(1))
    .measurement_time(Duration::from_secs(3))
}

criterion_group! {
  name = benches;
  config = configure();
  targets = bench_mount, bench_lookups
}
criterion_main!(benches);
