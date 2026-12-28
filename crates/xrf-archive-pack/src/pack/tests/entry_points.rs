//! Tests of volumes of one set under different entry points.

use std::path::PathBuf;

use xray_archive::{CHUNK_ID_COMPRESSED_MASK, CHUNK_ID_FILE_DESCRIPTORS};
use xrf_archive::ArchiveProject;
use xrf_testing::GeneratedResources;
use xrf_vfs::{
  XrayArchiveSource, XrayMountMode, XrayOutsideEntries, XrayRoots, XraySearch, XraySearchPath, XraySearchPlan, XrayVfs,
};

use crate::pack::config::{ArchivePackHeader, ArchivePackHeaderEntry};
use crate::pack::tests::fixtures::{empty_destination, mount, open, pack_volume, read, read_mounted};
use crate::unpack::{ArchiveUnpackResult, ArchiveUnpacker};

const CONFIGS: &[u8] = b"[configs]\n";
const SCRIPTS: &[u8] = b"[scripts]\n";

fn pack_at(scope: &str, name: &str, entry_point: &str, files: &[(&str, &[u8])]) -> PathBuf {
  pack_volume(&format!("entry_points/{scope}"), name, files, |config| {
    config.volume_settings.header =
      Some(ArchivePackHeader::default().with_overrides(&[ArchivePackHeaderEntry::new("entry_point", entry_point)]));
  })
}

fn outside(volume: PathBuf, count: usize, directories: &[&str]) -> XrayOutsideEntries {
  XrayOutsideEntries {
    volume,
    count,
    directories: directories.iter().map(ToString::to_string).collect(),
  }
}

#[test]
fn distinct_entry_points_keep_both_files() {
  let scope: &str = "distinct";
  let destination: PathBuf = empty_destination(&format!("entry_points/{scope}"));

  pack_at(scope, "a", "$fs_root$\\gamedata\\configs\\", &[("common.ltx", CONFIGS)]);
  pack_at(scope, "b", "$fs_root$\\gamedata\\scripts\\", &[("common.ltx", SCRIPTS)]);

  let project: ArchiveProject = open(&destination);

  assert_eq!(project.list_archives().len(), 2);
  assert_eq!(project.count_files(), 2, "one file per entry point");
  assert_eq!(project.list_shadowed().len(), 0, "neither file is a patch of the other");
  assert_eq!(read(&project, "configs\\common.ltx"), CONFIGS);
  assert_eq!(read(&project, "scripts\\common.ltx"), SCRIPTS);
  assert_eq!(
    &*project.find_file("configs\\common.ltx").expect("named").authored_name,
    "common.ltx",
    "the row name stays as the volume records it"
  );

  let unpacked: PathBuf = GeneratedResources::path(&format!("entry_points/{scope}/unpacked"));
  let _ = xrf_fs::remove_dir_all(&unpacked);
  let result: ArchiveUnpackResult = ArchiveUnpacker::unpack(&project, &unpacked).expect("set unpacks");

  assert_eq!(result.files_unpacked, 2);
  assert_eq!(
    xrf_fs::read(unpacked.join("gamedata/configs/common.ltx")).expect("configs file"),
    CONFIGS
  );
  assert_eq!(
    xrf_fs::read(unpacked.join("gamedata/scripts/common.ltx")).expect("scripts file"),
    SCRIPTS
  );

  assert_eq!(
    read_mounted(&destination, "configs\\common.ltx").as_deref(),
    Some(CONFIGS)
  );
  assert_eq!(
    read_mounted(&destination, "scripts\\common.ltx").as_deref(),
    Some(SCRIPTS)
  );
}

#[test]
fn the_same_entry_point_still_uses_the_later_volume() {
  let scope: &str = "same";
  let destination: PathBuf = empty_destination(&format!("entry_points/{scope}"));

  // Two spellings of one mount point: the engine compares paths without case, and `gamedata` means
  // `$fs_root$\gamedata\`.
  pack_at(scope, "a", "$fs_root$\\gamedata\\", &[("configs\\common.ltx", CONFIGS)]);
  pack_at(scope, "b", "gamedata", &[("configs\\common.ltx", SCRIPTS)]);

  let project: ArchiveProject = open(&destination);

  assert_eq!(project.count_files(), 1, "one mounted file");
  assert_eq!(read(&project, "configs\\common.ltx"), SCRIPTS, "the later volume wins");
  assert_eq!(
    project.list_shadowed().len(),
    1,
    "the earlier copy is the one the patch buried"
  );
  assert_eq!(project.list_shadowed().next().map(|copy| copy.volume), Some(0));
  assert_eq!(
    read_mounted(&destination, "configs\\common.ltx").as_deref(),
    Some(SCRIPTS)
  );
}

#[test]
fn a_volume_mounted_below_gamedata_is_found_at_its_engine_path() {
  let scope: &str = "below";
  let destination: PathBuf = empty_destination(&format!("entry_points/{scope}"));

  pack_at(scope, "a", "$fs_root$\\gamedata\\configs\\", &[("common.ltx", CONFIGS)]);

  let project: ArchiveProject = open(&destination);

  // An entry's name never depends on the other volumes of the set.
  assert_eq!(read(&project, "configs\\common.ltx"), CONFIGS);
  assert_eq!(
    &*project.find_file("configs\\common.ltx").expect("named").authored_name,
    "common.ltx"
  );
  assert_eq!(
    read_mounted(&destination, "configs\\common.ltx").as_deref(),
    Some(CONFIGS)
  );
  assert_eq!(
    read_mounted(&destination, "common.ltx"),
    None,
    "nothing is mounted at the authored name alone"
  );
}

#[test]
fn a_volume_mounted_outside_gamedata_is_reported_rather_than_mounted() {
  let scope: &str = "outside";
  let destination: PathBuf = empty_destination(&format!("entry_points/{scope}"));
  let volume: PathBuf = pack_at(scope, "a", "$fs_root$\\levels\\", &[("configs\\system.ltx", CONFIGS)]);

  // The engine registers it at `$fs_root$\levels\configs\system.ltx`, which no `$game_data$` lookup reaches.
  assert_eq!(read_mounted(&destination, "configs\\system.ltx"), None);
  assert_eq!(
    read(&open(&destination), "$fs_root$\\levels\\configs\\system.ltx"),
    CONFIGS,
    "the project names it where the engine registers it"
  );
  assert_eq!(
    mount(&destination, XrayMountMode::Volumes).list_outside_entries(),
    vec![outside(volume, 1, &["levels"])]
  );
}

#[test]
fn a_patch_outside_gamedata_is_reported_as_an_override_of_its_engine_path() {
  let scope: &str = "outside_patch";
  let destination: PathBuf = empty_destination(&format!("entry_points/{scope}"));

  pack_at(scope, "a", "$fs_root$\\levels\\", &[("l01\\level.ltx", CONFIGS)]);
  pack_at(scope, "b", "$fs_root$\\levels\\", &[("l01\\level.ltx", SCRIPTS)]);

  let project: ArchiveProject = open(&destination);
  let (overrides, collisions) = XrayArchiveSource::describe_overrides_of(&project);

  assert_eq!(read(&project, "$fs_root$\\levels\\l01\\level.ltx"), SCRIPTS);
  assert!(collisions.is_empty());
  assert_eq!(
    overrides
      .iter()
      .map(|entry| (entry.get_logical_path(), entry.shadowed.len()))
      .collect::<Vec<(&str, usize)>>(),
    vec![("$fs_root$\\levels\\l01\\level.ltx", 1)],
    "the engine registers both copies, so the patch hides one though no gamedata lookup reaches either"
  );
}

#[test]
fn a_volume_mounted_at_the_fs_root_mounts_only_what_it_places_in_gamedata() {
  let scope: &str = "fs_root";
  let destination: PathBuf = empty_destination(&format!("entry_points/{scope}"));
  let volume: PathBuf = pack_at(
    scope,
    "a",
    "$fs_root$\\",
    &[
      ("gamedata\\configs\\system.ltx", CONFIGS),
      ("bin\\settings.ltx", SCRIPTS),
    ],
  );

  assert_eq!(
    read_mounted(&destination, "configs\\system.ltx").as_deref(),
    Some(CONFIGS),
    "a name under gamedata\\ registers inside it"
  );
  assert_eq!(read_mounted(&destination, "gamedata\\configs\\system.ltx"), None);
  assert_eq!(
    mount(&destination, XrayMountMode::Volumes).list_outside_entries(),
    vec![outside(volume, 1, &["bin"])]
  );
}

#[test]
fn a_volume_at_the_fs_root_patches_one_mounted_in_gamedata() {
  let scope: &str = "fs_root_patch";
  let destination: PathBuf = empty_destination(&format!("entry_points/{scope}"));

  pack_at(scope, "a", "$fs_root$\\gamedata\\", &[("configs\\common.ltx", CONFIGS)]);
  pack_at(scope, "b", "$fs_root$\\", &[("gamedata\\configs\\common.ltx", SCRIPTS)]);

  // Both register at `$fs_root$\gamedata\configs\common.ltx`, so the later volume wins.
  assert_eq!(
    read_mounted(&destination, "configs\\common.ltx").as_deref(),
    Some(SCRIPTS)
  );
  assert!(
    mount(&destination, XrayMountMode::Volumes)
      .list_outside_entries()
      .is_empty()
  );
}

#[test]
fn an_installation_places_gamedata_where_its_fsgame_file_declares() {
  let scope: &str = "declared_data";
  let destination: PathBuf = empty_destination(&format!("entry_points/{scope}"));
  let installation: PathBuf = destination.parent().expect("installation root").to_path_buf();

  pack_at(scope, "a", "$fs_root$\\data\\", &[("configs\\data.ltx", CONFIGS)]);
  let gamedata: PathBuf = pack_at(
    scope,
    "b",
    "$fs_root$\\gamedata\\",
    &[("configs\\gamedata.ltx", SCRIPTS)],
  );

  xrf_fs::write(
    installation.join("fsgame.ltx"),
    "$arch_dir$ = false| false| $fs_root$| db\\\n$game_data$ = false| true| $fs_root$| data\\\n",
  )
  .expect("fsgame written");

  let installed: XraySearch = mount(&installation, XrayMountMode::Installation);

  assert!(installed.find("configs\\data.ltx").expect("lookup").is_some());
  assert!(
    installed.find("configs\\gamedata.ltx").expect("lookup").is_none(),
    "gamedata\\ is not this installation's gamedata"
  );
  assert_eq!(
    installed.list_outside_entries(),
    vec![outside(gamedata, 1, &["gamedata"])]
  );

  // Bare volumes use the engine's default gamedata, so they are opened again and not shared with the installation's
  // mounts.
  let installed: XraySearchPlan = XrayRoots::one(installation, XrayMountMode::Installation)
    .to_search_plan()
    .expect("installation plans");
  let bare: XraySearchPlan = XrayRoots::one(destination, XrayMountMode::Volumes)
    .to_search_plan()
    .expect("volumes plan");
  let mut vfs: XrayVfs = XrayVfs::new();

  installed.mount_into(&mut vfs).expect("installation mounts");
  bare.mount_into(&mut vfs).expect("volumes mount");

  let opened: usize = vfs.get_mounts().len();

  // Each plan reuses the volumes it opened before.
  installed.mount_into(&mut vfs).expect("installation mounts again");

  let steps: Vec<XraySearchPath> = bare.mount_into(&mut vfs).expect("volumes mount again");

  assert_eq!(
    vfs.get_mounts().len(),
    opened,
    "nothing opened twice under one data root"
  );

  let bare: XraySearch = XraySearch::new(vfs).with_search_paths(steps);

  assert!(bare.find("configs\\gamedata.ltx").expect("lookup").is_some());
  assert!(bare.find("configs\\data.ltx").expect("lookup").is_none());
}

#[test]
fn a_volume_without_a_header_keeps_its_name_table_plain() {
  // Without a metadata chunk, `CLocatorAPI::LoadArchive` deciphers a compressed name table as a Shadow of Chernobyl
  // one, so only a plain table reads correctly.
  let names: Vec<String> = (0..32)
    .map(|index| format!("configs\\misc\\entry_{index:02}.ltx"))
    .collect();
  let files: Vec<(&str, &[u8])> = names.iter().map(|name| (name.as_str(), CONFIGS)).collect();
  let volume: PathBuf = pack_volume("entry_points/headerless", "headerless", &files, |config| {
    config.volume_settings.header = None;
  });
  let bytes: Vec<u8> = xrf_fs::read(&volume).expect("the volume reads");
  let mut position: usize = 0;
  let mut table_id: Option<u32> = None;

  while position + 8 <= bytes.len() {
    let id: u32 = u32::from_le_bytes(bytes[position..position + 4].try_into().expect("four bytes"));
    let size: usize = u32::from_le_bytes(bytes[position + 4..position + 8].try_into().expect("four bytes")) as usize;

    if id & !CHUNK_ID_COMPRESSED_MASK == CHUNK_ID_FILE_DESCRIPTORS {
      table_id = Some(id);
    }

    position += 8 + size;
  }

  assert_eq!(
    table_id,
    Some(CHUNK_ID_FILE_DESCRIPTORS),
    "the name table is written plain"
  );
  assert_eq!(
    read(&open(volume.parent().expect("a volume has a directory")), &names[0]),
    CONFIGS
  );
}
