use std::path::{Path, PathBuf};

use xrf_fs::File;
use xrf_job::testing::create_test_pool;

use super::fixtures::{BLOCK, create_noise, create_root, create_text, find};
use crate::archive_project::ArchiveProject;
use crate::payload::ArchiveOpenVolumes;
use crate::volume::{ArchiveDescriptor, ArchiveEntryCoding, ArchiveFileDescriptor, ArchiveVolumeFormat};
use crate::xrfdb::{XrfdbEncoder, XrfdbPayload, XrfdbPayloadLocation, XrfdbVolumeWriter};

/// Writes one volume holding `contents` as `entry.bin`.
fn write_one(path: &Path, contents: &[u8]) {
  let mut writer: XrfdbVolumeWriter = XrfdbVolumeWriter::create(path, "gamedata\\").expect("volume created");

  writer
    .write_entry("entry.bin", &XrfdbEncoder::new().encode(contents.to_vec()))
    .expect("entry written");
  writer.finish().expect("volume finished");
}

#[test]
fn every_kind_of_entry_comes_back() {
  let root: PathBuf = create_root("every_kind");
  let text: Vec<u8> = create_text(1000);
  let noise: Vec<u8> = create_noise(1000);
  // Its middle block does not shrink, and its last is cut short.
  let mixed: Vec<u8> = [create_text(BLOCK), create_noise(BLOCK), create_text(BLOCK / 2 + 1)].concat();
  let mut encoder: XrfdbEncoder = XrfdbEncoder::new();
  let mut writer: XrfdbVolumeWriter =
    XrfdbVolumeWriter::create(root.join("all.xrfdb0"), "gamedata\\configs\\").expect("volume created");

  writer.write_directory("misc\\").expect("directory written");
  writer
    .write_entry("noise.ogg", &encoder.encode(noise.clone()))
    .expect("raw written");

  let shared: XrfdbPayloadLocation = writer
    .write_entry("text.ltx", &encoder.encode(text.clone()))
    .expect("text written");

  writer
    .write_entry("misc\\mixed.geom", &encoder.encode(mixed.clone()))
    .expect("mixed written");
  writer.write_alias("misc\\другой.ltx", &shared).expect("alias written");
  writer
    .write_entry("empty.ltx", &encoder.encode(Vec::new()))
    .expect("empty written");
  writer.finish().expect("volume finished");

  let project: ArchiveProject = ArchiveProject::new(root.join("all.xrfdb0")).expect("the volume opens");
  let volume: &ArchiveDescriptor = &project.list_archives()[0];

  assert_eq!(volume.format, ArchiveVolumeFormat::Xrfdb);
  assert_eq!(volume.mount_prefix, "gamedata\\configs\\");
  assert_eq!(volume.output_root_path, Path::new("gamedata\\configs\\"));
  assert!(find(&project, "configs\\misc\\").is_directory);

  let volumes: ArchiveOpenVolumes<'_> = project.open_volumes().expect("the volume opens for reads");

  for (name, coding, contents) in [
    ("configs\\noise.ogg", ArchiveEntryCoding::Raw, &noise),
    ("configs\\text.ltx", ArchiveEntryCoding::Lz4, &text),
    ("configs\\misc\\mixed.geom", ArchiveEntryCoding::Lz4, &mixed),
    ("configs\\misc\\другой.ltx", ArchiveEntryCoding::Lz4, &text),
    ("configs\\empty.ltx", ArchiveEntryCoding::Raw, &Vec::new()),
  ] {
    let entry: &ArchiveFileDescriptor = find(&project, name);
    let copy: PathBuf = root.join("copy.bin");

    assert_eq!(entry.coding, coding, "{name}");
    assert!(
      volumes.read_bytes(entry).expect("the entry reads") == *contents,
      "{name}"
    );
    assert!(
      volumes.read_verified(entry).expect("the entry verifies") == *contents,
      "{name}"
    );

    volumes
      .write_verified(&mut File::create(&copy).expect("a copy is created"), entry)
      .expect("the entry copies");

    assert!(
      xrf_fs::read(&copy).expect("the copy reads") == *contents,
      "{name} copied"
    );
  }

  assert_eq!(project.list_shared_payloads().len(), 1, "the alias shares its payload");
}

#[test]
fn a_range_is_the_same_bytes_as_the_whole() {
  let root: PathBuf = create_root("ranges");
  let coded: Vec<u8> = [create_text(BLOCK), create_noise(BLOCK), create_text(BLOCK + 100)].concat();

  write_one(&root.join("coded.xrfdb"), &coded);
  write_one(&root.join("raw.xrfdb"), &create_noise(1000));

  for (volume, size) in [("coded.xrfdb", coded.len()), ("raw.xrfdb", 1000)] {
    let project: ArchiveProject = ArchiveProject::new(root.join(volume)).expect("the volume opens");
    let volumes: ArchiveOpenVolumes<'_> = project.open_volumes().expect("the volume opens for reads");
    let entry: &ArchiveFileDescriptor = find(&project, "entry.bin");
    let whole: Vec<u8> = volumes.read_bytes(entry).expect("the entry reads");

    for (start, end) in [
      (0, 10),
      (500, 900),
      (BLOCK - 3, BLOCK + 3),
      (BLOCK + 7, BLOCK + 8),
      (100, 2 * BLOCK + 50),
      (size - 1, size),
      (size, size),
    ] {
      if end <= size {
        let mut part: Vec<u8> = vec![0; end - start];

        volumes
          .read_range(entry, start as u64, &mut part)
          .expect("the range reads");

        assert!(part == whole[start..end], "{volume} {start}..{end}");
      }
    }

    for start in [size as u64, u64::MAX] {
      assert!(
        volumes.read_range(entry, start, &mut [0]).is_err(),
        "{volume} past its end at {start}"
      );
    }
  }
}

#[test]
fn a_large_entry_reads_the_same_on_a_pool() {
  let root: PathBuf = create_root("pool");
  let contents: Vec<u8> = [create_text(5 * BLOCK), create_noise(BLOCK), create_text(123)].concat();

  write_one(&root.join("large.xrfdb"), &contents);

  let project: ArchiveProject = ArchiveProject::new(root.join("large.xrfdb")).expect("the volume opens");
  let entry: &ArchiveFileDescriptor = find(&project, "entry.bin");
  let volumes: ArchiveOpenVolumes<'_> = project.open_volume_of(entry).expect("the volume opens to read");
  let read: Vec<u8> =
    create_test_pool(4).install(|| volumes.read_bytes_parallel(entry).expect("the entry reads on a pool"));

  assert!(read == contents);
}

#[test]
fn blocks_compressed_by_several_workers_are_the_same_payload() {
  for contents in [
    [create_text(3 * BLOCK), create_text(123)].concat(),
    create_noise(2 * BLOCK),
    Vec::new(),
  ] {
    let alone: XrfdbPayload = XrfdbEncoder::new().encode(contents.clone());
    let together: XrfdbPayload = create_test_pool(4).install(|| XrfdbEncoder::encode_parallel(contents));

    assert_eq!(together.get_coding(), alone.get_coding());
    assert!(together.get_stored() == alone.get_stored());
  }
}

#[test]
fn a_range_reads_no_block_outside_it() {
  let root: PathBuf = create_root("touched");
  let path: PathBuf = root.join("damaged.xrfdb");
  let contents: Vec<u8> = create_text(3 * BLOCK);

  write_one(&path, &contents);

  // The first block becomes one no decoder takes.
  let offset: usize = find(&ArchiveProject::new(&path).expect("the volume opens"), "entry.bin").offset as usize;
  let mut bytes: Vec<u8> = xrf_fs::read(&path).expect("the volume reads");

  bytes[offset..offset + 64].fill(0xFF);
  xrf_fs::write(&path, bytes).expect("the damage is written");

  let project: ArchiveProject = ArchiveProject::new(&path).expect("a damaged payload does not stop a volume opening");
  let entry: &ArchiveFileDescriptor = find(&project, "entry.bin");
  let volumes: ArchiveOpenVolumes<'_> = project.open_volumes().expect("the volume opens for reads");
  let mut last: Vec<u8> = vec![0; BLOCK];

  volumes
    .read_range(entry, 2 * BLOCK as u64, &mut last)
    .expect("a range past the damage reads");

  assert!(last == contents[2 * BLOCK..]);
  assert!(
    volumes
      .read_bytes(entry)
      .expect_err("the whole entry does not")
      .to_string()
      .contains("entry.bin")
  );
}
