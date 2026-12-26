//! Tests of the volume size cap on the written files.

use xrf_archive::{ArchiveFileDescriptor, ArchiveProject};
use xrf_error::XrfError;

use crate::pack::ArchivePacker;
use crate::pack::config::{ArchivePackMode, ArchiveVolumeSettings};
use crate::pack::tests::fixtures::{
  CONFIG, assert_one_payload, assert_volumes_within, borrow_files, create_config, descriptor, distinct_files, open,
  pack, read,
};

fn assert_pack_rejects_invalid_volume_size(scope: &str, max_volume_size: u64) {
  let (mut config, destination) = create_config(scope, &[("configs\\system.ltx", CONFIG)]);

  config.volume_settings.max_volume_size = Some(max_volume_size);

  assert!(matches!(ArchivePacker::pack(&config), Err(XrfError::Invalid { .. })));
  assert!(!destination.exists(), "an invalid configuration creates no destination");
}

#[test]
fn splits_volumes_at_the_configured_size() {
  const MAX_VOLUME_SIZE: u64 = 8 * 1024;

  let files: Vec<(String, Vec<u8>)> = distinct_files(8, "dds", 4096);
  let (result, destination) = pack(
    "splits_volumes_at_the_configured_size",
    &borrow_files(&files),
    |config| config.volume_settings.max_volume_size = Some(MAX_VOLUME_SIZE),
  );
  let project: ArchiveProject = open(&destination);

  assert!(result.volumes.len() > 1, "the set spans several volumes");
  assert_eq!(project.list_archives().len(), result.volumes.len());

  assert_eq!(result.volumes[0].file_name().expect("name"), "packed.db0");
  assert_eq!(result.volumes[1].file_name().expect("name"), "packed.db1");

  // Each volume lists the directories of the whole tree.
  assert!(
    open(&result.volumes[1])
      .find_file("textures\\")
      .expect("directory row")
      .is_directory
  );

  // Two 4096-byte payloads fit in 8192 bytes only without the chunk headers and the descriptor table.
  assert_volumes_within(&result, MAX_VOLUME_SIZE);

  for (name, contents) in &files {
    assert_eq!(read(&project, name), *contents, "'{name}' survives the split");
  }
}

#[test]
fn places_an_entry_by_the_size_it_is_stored_at() {
  const MAX_VOLUME_SIZE: u64 = 4 * 1024;

  // Repetitive text needs several volumes when stored and one when compressed.
  let files: Vec<(String, Vec<u8>)> = (0..8u8)
    .map(|index| {
      (
        format!("configs\\generated_{index}.ltx"),
        format!("[section_{index}]\n{}", "value = 1\n".repeat(150)).into_bytes(),
      )
    })
    .collect();
  let borrowed: Vec<(&str, &[u8])> = borrow_files(&files);
  let scope: &str = "places_an_entry_by_the_size_it_is_stored_at";

  let (compressed, compressed_destination) = pack(&format!("{scope}/compress"), &borrowed, |config| {
    config.volume_settings.max_volume_size = Some(MAX_VOLUME_SIZE);
  });
  let (stored, _) = pack(&format!("{scope}/store"), &borrowed, |config| {
    config.volume_settings.max_volume_size = Some(MAX_VOLUME_SIZE);
    config.volume_settings.mode = ArchivePackMode::Store;
  });

  assert_eq!(compressed.files_compressed, files.len(), "every entry shrank");
  assert!(
    compressed.volumes.len() < stored.volumes.len(),
    "a placement reading the source size would split these {} compressed volume(s) like the {} stored one(s)",
    compressed.volumes.len(),
    stored.volumes.len()
  );

  assert_volumes_within(&compressed, MAX_VOLUME_SIZE);
  assert_volumes_within(&stored, MAX_VOLUME_SIZE);

  let project: ArchiveProject = open(&compressed_destination);

  for (name, contents) in &files {
    assert_eq!(read(&project, name), *contents, "'{name}' survives the split");
  }
}

#[test]
fn keeps_a_cap_its_descriptors_and_header_nearly_fill() {
  const MAX_VOLUME_SIZE: u64 = 512;

  // Long names and tiny payloads, so the descriptor table fills the volume.
  let files: Vec<(String, Vec<u8>)> = (0..12u8)
    .map(|index| {
      (
        format!("textures\\a_intentionally_long_entry_name_{index}.dds"),
        vec![b'a' + index; 4],
      )
    })
    .collect();
  let (result, destination) = pack(
    "keeps_a_cap_its_descriptors_and_header_nearly_fill",
    &borrow_files(&files),
    |config| config.volume_settings.max_volume_size = Some(MAX_VOLUME_SIZE),
  );
  let project: ArchiveProject = open(&destination);

  assert!(result.volumes.len() > 1, "the table alone spans several volumes");
  assert_volumes_within(&result, MAX_VOLUME_SIZE);

  for (name, contents) in &files {
    assert_eq!(read(&project, name), *contents, "'{name}' survives the split");
  }
}

#[test]
fn rejects_a_zero_volume_size_before_writing() {
  assert_pack_rejects_invalid_volume_size("rejects_a_zero_volume_size_before_writing", 0);
}

#[test]
fn rejects_an_oversized_volume_before_writing() {
  assert_pack_rejects_invalid_volume_size(
    "rejects_an_oversized_volume_before_writing",
    ArchiveVolumeSettings::VOLUME_SIZE_MAX + 1,
  );
}

#[test]
fn refuses_a_cap_no_volume_could_open_within() {
  // Smaller than the chunks every volume repeats.
  assert_pack_rejects_invalid_volume_size("refuses_a_cap_no_volume_could_open_within", 64);
}

#[test]
fn refuses_an_entry_no_volume_of_that_size_could_hold() {
  let (mut config, _) = create_config(
    "refuses_an_entry_no_volume_of_that_size_could_hold",
    &[("textures\\wall.dds", &[0x44; 4096])],
  );

  // Room for the chunks every volume repeats, but not for this entry.
  config.volume_settings.max_volume_size = Some(512);

  assert!(matches!(ArchivePacker::pack(&config), Err(XrfError::Invalid { .. })));
}

#[test]
fn an_alias_stays_inside_the_volume_holding_its_payload() {
  const MAX_VOLUME_SIZE: u64 = 12 * 1024;
  const SHARED: &[u8] = &[b'x'; 4096];

  // Two payloads of this size fit in one volume and three do not. The names set the order they are written in.
  let files: [(&str, &[u8]); 5] = [
    ("textures\\a.dds", SHARED),
    ("textures\\b.dds", SHARED),
    ("textures\\c.dds", &[b'y'; 4096]),
    ("textures\\d.dds", &[b'z'; 4096]),
    ("textures\\e.dds", SHARED),
  ];
  let (result, destination) = pack(
    "an_alias_stays_inside_the_volume_holding_its_payload",
    &files,
    |config| config.volume_settings.max_volume_size = Some(MAX_VOLUME_SIZE),
  );
  let project: ArchiveProject = open(&destination);

  assert_eq!(result.volumes.len(), 2);
  assert_volumes_within(&result, MAX_VOLUME_SIZE);

  let shared: &ArchiveFileDescriptor = assert_one_payload(&project, &["textures\\a.dds", "textures\\b.dds"]);

  assert_eq!(shared.volume, 0);

  // An alias cannot point into another volume, so the payload is written again.
  let again: &ArchiveFileDescriptor = descriptor(&project, "textures\\e.dds");

  assert_eq!(again.volume, 1, "the third copy lands in the volume the split opened");
  assert_eq!(
    result.files_aliased, 1,
    "only the copy sharing a volume with its twin is an alias"
  );
  assert_eq!(result.files_stored, 4);

  for (name, contents) in files {
    assert_eq!(read(&project, name), contents, "'{name}' survives the split");
  }
}

#[test]
fn an_alias_whose_row_does_not_fit_is_written_again_in_the_next_volume() {
  const MAX_VOLUME_SIZE: u64 = 512;

  // Identical tiny payloads under long names, so alias rows fill the volume. An alias that no longer fits becomes the
  // first payload of the next volume.
  let files: Vec<(String, Vec<u8>)> = (0..12u8)
    .map(|index| {
      (
        format!("textures\\a_intentionally_long_entry_name_{index}.dds"),
        vec![b'a'; 4],
      )
    })
    .collect();
  let (result, destination) = pack(
    "an_alias_whose_row_does_not_fit_is_written_again_in_the_next_volume",
    &borrow_files(&files),
    |config| config.volume_settings.max_volume_size = Some(MAX_VOLUME_SIZE),
  );
  let project: ArchiveProject = open(&destination);

  assert!(result.volumes.len() > 1, "the rows alone span several volumes");
  assert_volumes_within(&result, MAX_VOLUME_SIZE);

  // One payload per volume, shared by every other entry in it.
  assert_eq!(result.files_stored, result.volumes.len());
  assert_eq!(result.files_aliased, files.len() - result.volumes.len());

  for volume in 0..result.volumes.len() {
    let volume: u32 = u32::try_from(volume).expect("volume index");
    let names: Vec<&str> = files
      .iter()
      .map(|(name, _)| name.as_str())
      .filter(|name| descriptor(&project, name).volume == volume)
      .collect();

    assert!(!names.is_empty(), "volume {volume} holds entries");
    assert_one_payload(&project, &names);
  }

  for (name, contents) in &files {
    assert_eq!(read(&project, name), *contents, "'{name}' survives the split");
  }
}
