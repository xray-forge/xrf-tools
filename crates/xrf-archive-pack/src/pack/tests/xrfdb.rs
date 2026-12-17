//! The `.xrfdb` half of the format seam: what its volumes hold, where they are cut, and what beside them is refused.
//! Placement, aliases and events are shared with `.db` and tested there.

use xrf_archive::{ArchiveDescriptor, ArchiveEntryCoding, ArchiveProject, ArchiveVolumeFormat};
use xrf_job::testing::create_test_pool;

use crate::pack::config::{
  ArchivePackConfig, ArchivePackHeader, ArchivePackHeaderEntry, ArchivePackMode, ArchiveVolumeExtension,
};
use crate::pack::tests::fixtures::{
  BINARY, CONFIG, assert_one_payload, assert_volumes_within, borrow_files, create_config, descriptor, distinct_files,
  open, pack, read,
};
use crate::pack::{ArchivePackOptions, ArchivePacker};

/// A payload the format compresses, which a `.db` volume would store.
const TEXTURE: &[u8] = &[0x20; 4096];

fn as_xrfdb(config: &mut ArchivePackConfig) {
  config.volume_settings.volume_extension = ArchiveVolumeExtension::Xrfdb;
}

#[test]
fn compresses_whatever_shrinks_and_stores_the_rest() {
  let files: [(&str, &[u8]); 5] = [
    ("configs\\empty.ltx", b""),
    ("configs\\system.ltx", CONFIG),
    ("sounds\\noise.ogg", BINARY),
    ("textures\\copy.dds", TEXTURE),
    ("textures\\wall.dds", TEXTURE),
  ];
  let (result, destination) = pack("xrfdb_compresses_whatever_shrinks", &files, as_xrfdb);
  let project: ArchiveProject = open(&destination);
  let volume: &ArchiveDescriptor = &project.list_archives()[0];

  assert_eq!(result.volumes, [destination.join("packed.xrfdb")]);
  assert_eq!(volume.format, ArchiveVolumeFormat::Xrfdb);
  assert_eq!(volume.mount_prefix, "gamedata\\");

  assert_eq!(result.files_compressed, 2);
  assert_eq!(result.files_stored, 2);
  assert_eq!(result.files_aliased, 1);

  assert_eq!(
    descriptor(&project, "sounds\\noise.ogg").coding,
    ArchiveEntryCoding::Raw
  );
  assert_eq!(
    assert_one_payload(&project, &["textures\\copy.dds", "textures\\wall.dds"]).coding,
    ArchiveEntryCoding::Lz4
  );
  assert!(project.find_file("textures\\").expect("directory row").is_directory);

  for (name, contents) in files {
    assert_eq!(read(&project, name), contents, "'{name}'");
  }
}

#[test]
fn store_mode_compresses_nothing() {
  let (result, destination) = pack("xrfdb_store_mode", &[("textures\\wall.dds", TEXTURE)], |config| {
    as_xrfdb(config);
    config.volume_settings.mode = ArchivePackMode::Store;
  });
  let project: ArchiveProject = open(&destination);

  assert_eq!(result.files_stored, 1);
  assert_eq!(
    descriptor(&project, "textures\\wall.dds").coding,
    ArchiveEntryCoding::Raw
  );
}

#[test]
fn splits_only_at_a_cap_that_was_asked_for() {
  const MAX_VOLUME_SIZE: u64 = 8 * 1024;

  let files: Vec<(String, Vec<u8>)> = distinct_files(8, "dds", 4096);
  let (result, destination) = pack("xrfdb_splits_at_a_cap", &borrow_files(&files), |config| {
    as_xrfdb(config);
    config.volume_settings.mode = ArchivePackMode::Store;
    config.volume_settings.max_volume_size = Some(MAX_VOLUME_SIZE);
  });
  let project: ArchiveProject = open(&destination);

  assert!(result.volumes.len() > 1);
  assert_eq!(result.volumes[1], destination.join("packed.xrfdb1"));
  assert_volumes_within(&result, MAX_VOLUME_SIZE);

  for (name, contents) in &files {
    assert_eq!(read(&project, name), *contents, "'{name}'");
  }
}

#[test]
fn mounts_where_the_header_says() {
  let (_, destination) = pack(
    "xrfdb_mounts_where_the_header_says",
    &[("level.ltx", CONFIG)],
    |config| {
      as_xrfdb(config);
      config.volume_settings.header =
        Some(
          ArchivePackHeader::default().with_overrides(&[ArchivePackHeaderEntry::new(
            "entry_point",
            "$fs_root$\\gamedata\\levels\\",
          )]),
        );
    },
  );

  assert_eq!(open(&destination).list_archives()[0].mount_prefix, "gamedata\\levels\\");
}

#[test]
fn a_set_is_the_same_bytes_on_any_number_of_workers() {
  let mut files: Vec<(String, Vec<u8>)> = distinct_files(20, "dds", 4096);

  files.push((String::from("configs\\system.ltx"), CONFIG.to_vec()));

  let [one, several] = [1, 4].map(|workers| {
    let (result, _) =
      create_test_pool(workers).install(|| pack(&format!("xrfdb_workers_{workers}"), &borrow_files(&files), as_xrfdb));

    xrf_fs::read(&result.volumes[0]).expect("volume reads")
  });

  assert!(one == several);
}

#[test]
fn a_destination_holding_the_other_format_is_refused_even_forced() {
  for (scope, occupant, extension) in [
    ("other_format_db", "base.db0", ArchiveVolumeExtension::Xrfdb),
    ("other_format_xrfdb", "base.XRFDB", ArchiveVolumeExtension::Db),
  ] {
    let (mut config, destination) = create_config(scope, &[("configs\\system.ltx", CONFIG)]);

    config.volume_settings.volume_extension = extension;
    xrf_fs::create_dir_all(&destination).expect("destination");
    xrf_fs::write(destination.join(occupant), b"kept").expect("occupant");

    let error: String = ArchivePacker::pack_opt(&config, ArchivePackOptions::default().with_force(true))
      .expect_err("the set could not be read")
      .to_string();

    assert!(error.contains(occupant), "{error}");
    assert_eq!(
      xrf_fs::read_dir(&destination).expect("destination lists").count(),
      1,
      "nothing was written"
    );
  }
}
