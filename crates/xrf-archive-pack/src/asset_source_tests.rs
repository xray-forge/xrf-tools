//! Tests mounting a freshly packed volume set as an asset source.

use std::path::PathBuf;

use xrf_archive::{ArchiveFileDescriptor, ArchiveProject};
use xrf_testing::{GeneratedResources, GeneratedTree};
use xrf_vfs::{
  XrayArchiveSource, XrayAsset, XrayAssetContainer, XrayAssetSource, XrayAssetType, XrayLookupScope, XrayMountMode,
  XrayRootProbe, XraySearch, XraySearchPath, XraySearchPlan, XrayShadowedCopy, XrayShadowingEntry, XraySourceKind,
  XrayVfs,
};

use crate::pack::ArchivePacker;
use crate::pack::config::{ArchivePackConfig, ArchivePackDirectory};

const TEXTURE: &[u8] = &[0x44, 0x44, 0x53, 0x20, 0x01, 0x02, 0x03, 0xfe];
const CONFIG: &[u8] = b"[section]\nvalue = 1\n";
const PATCHED: &[u8] = b"patched";

fn search_all(vfs: XrayVfs) -> XraySearch {
  XraySearch::new(vfs).with_search_path("all", XrayLookupScope::all())
}

fn search_root(root: &PathBuf) -> XraySearch {
  XraySearchPlan::new()
    .with_root_mode("gamedata", root, XrayMountMode::Directory)
    .expect("plan")
    .open()
    .expect("mounts")
}

fn mount(scope: &str, files: &[(&str, &[u8])]) -> XrayArchiveSource {
  let source: PathBuf =
    GeneratedTree::fill(&format!("archive_asset_source/{scope}/gamedata"), files).expect("source directory");
  let destination: PathBuf = GeneratedResources::path(&format!("archive_asset_source/{scope}/db"));

  let _ = xrf_fs::remove_dir_all(&destination);

  let mut config: ArchivePackConfig = ArchivePackConfig::new(&source, &destination, "packed");

  config.include_directories = vec![ArchivePackDirectory {
    is_recursive: true,
    path: String::new(),
  }];

  ArchivePacker::pack(&config).expect("archive packs");

  XrayArchiveSource::read(&destination).expect("volume set mounts")
}

/// Packs each tree into its own volume, because a case-insensitive filesystem cannot hold two spellings of one name in
/// one directory.
fn mount_volumes(scope: &str, volumes: &[(&str, &str, &[u8])]) -> XrayArchiveSource {
  let destination: PathBuf = GeneratedResources::path(&format!("archive_asset_source/{scope}/db"));

  let _ = xrf_fs::remove_dir_all(&destination);

  for (volume, name, contents) in volumes {
    let source: PathBuf = GeneratedTree::fill(&format!("archive_asset_source/{scope}/{volume}"), &[(name, contents)])
      .expect("source directory");
    let mut config: ArchivePackConfig = ArchivePackConfig::new(&source, &destination, volume);

    config.include_directories = vec![ArchivePackDirectory {
      is_recursive: true,
      path: String::new(),
    }];

    ArchivePacker::pack(&config).expect("archive packs");
  }

  XrayArchiveSource::read(&destination).expect("volume set mounts")
}

#[test]
fn reports_itself_as_a_read_only_archive() {
  let source: XrayArchiveSource = mount("read_only", &[("textures\\wpn\\wpn_ak74.dds", TEXTURE)]);

  assert_eq!(source.get_kind(), XraySourceKind::Archive);
  assert!(!source.is_writable());
  assert!(source.get_writable_path("textures\\wpn\\wpn_ak74.dds").is_none());
}

#[test]
fn contains_and_reads_a_packed_entry_by_logical_path() {
  let source: XrayArchiveSource = mount("reads", &[("textures\\wpn\\wpn_ak74.dds", TEXTURE)]);

  assert!(source.contains("textures\\wpn\\wpn_ak74.dds"));
  assert!(!source.contains("textures\\wpn\\wpn_val.dds"));
  assert_eq!(source.read("textures\\wpn\\wpn_ak74.dds").unwrap(), TEXTURE);
}

#[test]
fn locates_an_entry_in_its_volume_set_rather_than_on_disk() {
  let source: XrayArchiveSource = mount("locates", &[("textures\\wpn\\wpn_ak74.dds", TEXTURE)]);

  assert!(matches!(
    source.locate("textures\\wpn\\wpn_ak74.dds"),
    Some(XrayAssetContainer::Archive { .. })
  ));
  assert_eq!(source.locate("textures\\wpn\\wpn_val.dds"), None);
}

#[test]
fn enumerates_entries_and_narrows_by_prefix() {
  let source: XrayArchiveSource = mount(
    "enumerates",
    &[
      ("textures\\wpn\\wpn_ak74.dds", TEXTURE),
      ("configs\\system.ltx", CONFIG),
      ("configs\\weapons\\ak74.ltx", CONFIG),
      ("configs\\empty.ltx", b""),
    ],
  );

  // A volume also records its directories, which must not appear as assets.
  assert_eq!(source.list_entries(None).count(), 4);
  assert_eq!(source.list_entries(Some("configs")).count(), 3);
  assert!(!source.contains("configs"), "a directory entry is not an asset");
  assert!(!source.contains("textures\\wpn"));
  assert!(source.contains("configs\\empty.ltx"), "a zero-byte file is an asset");
  assert_eq!(source.read("configs\\empty.ltx").expect("empty file reads"), b"");
}

#[test]
fn resolves_a_texture_reference_once_mounted_in_a_vfs() {
  let source: XrayArchiveSource = mount("vfs", &[("textures\\wpn\\wpn_ak74.dds", TEXTURE)]);

  let mut vfs: XrayVfs = XrayVfs::new();

  vfs.mount("", Box::new(source)).expect("archive mounts");

  let search: XraySearch = search_all(vfs);
  let location: XrayAsset = search
    .resolve(XrayAssetType::Dds, "wpn\\wpn_ak74")
    .expect("lookup succeeds")
    .into_asset()
    .expect("texture resolves");

  assert_eq!(location.get_logical_path().as_str(), "textures\\wpn\\wpn_ak74.dds");
  assert_eq!(location.to_physical_path(), None);
  assert_eq!(search.read("textures\\wpn\\wpn_ak74.dds").unwrap(), TEXTURE);
}

#[test]
fn an_asset_located_in_a_volume_set_reads_back_through_the_mount_that_answered() {
  // An asset's container names its volume, while the mount's root is the directory holding the whole set.
  let source: XrayArchiveSource = mount_volumes(
    "read_back",
    &[
      ("base", "configs\\system.ltx", CONFIG),
      ("patch", "textures\\wpn\\wpn_ak74.dds", TEXTURE),
    ],
  );

  let mut vfs: XrayVfs = XrayVfs::new();

  vfs.mount("", Box::new(source)).expect("archive mounts");

  let search: XraySearch = search_all(vfs);

  for (path, expected) in [
    ("configs\\system.ltx", CONFIG),
    ("textures\\wpn\\wpn_ak74.dds", TEXTURE),
  ] {
    let asset: XrayAsset = search.find(path).expect("lookup succeeds").expect("the entry resolves");

    assert_eq!(search.read_asset(&asset).expect("the located asset reads"), expected);
  }
}

#[test]
fn a_loose_file_wins_over_the_same_name_in_an_archive() {
  // `fsgame.ltx` lists the archives before gamedata, so loose files win.
  let archived: XrayArchiveSource = mount("override", &[("textures\\wpn\\wpn_ak74.dds", TEXTURE)]);

  let loose: PathBuf = GeneratedResources::create_dir("archive_asset_source/override/loose").expect("loose directory");

  xrf_fs::create_dir_all(loose.join("textures/wpn")).expect("loose directory");
  xrf_fs::write(loose.join("textures/wpn/wpn_ak74.dds"), b"loose").expect("loose file");

  let mut vfs: XrayVfs = XrayVfs::new();

  vfs.mount_directory("", &loose).expect("directory mounts");
  vfs.mount("", Box::new(archived)).expect("archive mounts");

  let search: XraySearch = search_all(vfs);
  let entries: Vec<XrayShadowingEntry> = search.list_shadowing_entries();

  assert_eq!(search.read("textures\\wpn\\wpn_ak74.dds").unwrap(), b"loose");
  assert_eq!(
    entries[0].shadowed.len(),
    1,
    "the archived copy stays reportable behind the override"
  );
}

#[test]
fn a_directory_of_volumes_is_planned_as_an_archive_source() {
  // A directory of volumes must not be mounted as a loose tree, which would list `packed.db0` as an asset.
  mount("planned", &[("meshes\\wpn\\wpn_ak74.ogf", TEXTURE)]);

  let volumes: PathBuf = GeneratedResources::path("archive_asset_source/planned/db");

  assert!(XrayRootProbe::holds_volumes(&volumes), "the packer wrote volumes there");

  let mut vfs: XrayVfs = XrayVfs::new();
  let steps: Vec<XraySearchPath> = XraySearchPlan::new()
    .with_root("browsed root", &volumes)
    .expect("volumes plan")
    .mount_into(&mut vfs)
    .expect("volumes mount");

  let search: XraySearch = XraySearch::new(vfs).with_search_paths(steps);
  let listed: Vec<String> = search
    .list_assets(XrayAssetType::Ogf)
    .into_iter()
    .map(|asset| asset.get_logical_path().as_str().to_string())
    .collect();

  assert_eq!(
    listed,
    ["meshes\\wpn\\wpn_ak74.ogf"],
    "the volume's assets are browsable"
  );
  assert_eq!(
    search
      .resolve(XrayAssetType::Ogf, "wpn\\wpn_ak74")
      .expect("lookup succeeds")
      .get_asset()
      .and_then(|asset| asset.to_physical_path()),
    None,
    "an archived model has no filesystem path, which is why it is addressed logically"
  );
}

#[test]
fn a_case_only_duplicate_across_volumes_is_an_override_resolved_by_volume_order() {
  let source: XrayArchiveSource = mount_volumes(
    "case_collision",
    &[
      ("base", "textures\\wpn\\wpn_ak74.dds", TEXTURE),
      ("patch", "Textures\\Wpn\\WPN_AK74.DDS", PATCHED),
    ],
  );

  assert_eq!(
    source
      .read("textures\\wpn\\wpn_ak74.dds")
      .expect("the folded identity reads"),
    PATCHED,
    "the later volume answers, as CLocatorAPI::Register resolves it"
  );

  assert!(
    source.get_collisions().is_empty(),
    "volume order is a priority to appeal to, so nothing here is unreachable"
  );

  let shadowed: &[XrayShadowedCopy] = source.list_shadowed();

  assert_eq!(shadowed.len(), 1, "one identity, one buried copy");
  assert_eq!(
    shadowed[0].asset.get_logical_path().as_str(),
    "textures\\wpn\\wpn_ak74.dds"
  );
  assert_eq!(shadowed[0].size, TEXTURE.len() as u64, "the base copy the patch buried");
}

#[test]
fn an_exact_name_override_across_volumes_is_precedence_rather_than_a_collision() {
  // Two volumes naming one file identically is shadowing with a defined winner, not an authoring error.
  let source: XrayArchiveSource = mount_volumes(
    "exact_override",
    &[
      ("base", "configs\\system.ltx", CONFIG),
      ("patch", "configs\\system.ltx", PATCHED),
    ],
  );

  assert_eq!(source.read("configs\\system.ltx").expect("reads"), PATCHED);
  assert!(source.get_collisions().is_empty());

  let project: &ArchiveProject = source.get_project();

  assert_eq!(
    project
      .find_file("configs\\system.ltx")
      .expect("the surviving row")
      .volume,
    1,
    "the patch volume holds the row the table kept"
  );

  // Every volume repeats the directory rows, so displaced ones are not kept.
  let displaced: Vec<&ArchiveFileDescriptor> = project.list_shadowed().collect();

  assert_eq!(displaced.len(), 1, "the base copy, and no directory rows");
  assert_eq!(displaced[0].volume, 0, "the base volume, which the patch outranks");
  assert_eq!(displaced[0].size_real as usize, CONFIG.len());

  let shadowed: &[XrayShadowedCopy] = source.list_shadowed();

  assert_eq!(shadowed.len(), 1);
  assert_eq!(shadowed[0].asset.get_logical_path().as_str(), "configs\\system.ltx");
  assert_eq!(shadowed[0].size, CONFIG.len() as u64);
}

#[test]
fn a_recorded_checksum_is_answered_without_reading_the_payload() {
  let source: XrayArchiveSource = mount("recorded_crc", &[("configs\\system.ltx", CONFIG)]);
  let recorded: u32 = source
    .get_recorded_crc("configs\\system.ltx")
    .expect("an archived entry records its checksum");

  assert_eq!(
    recorded,
    ArchiveFileDescriptor::crc_of(CONFIG),
    "it is the checksum of the payload"
  );
  assert!(
    source.get_recorded_crc("configs\\absent.ltx").is_none(),
    "an entry the set does not hold records nothing"
  );
}

#[test]
fn a_loose_source_records_no_checksum_of_its_own() {
  // A directory would have to read the file to compute a checksum, so it records none.
  let root: PathBuf =
    GeneratedResources::create_dir("archive_asset_source/loose_crc/gamedata").expect("source directory");

  xrf_fs::create_dir_all(root.join("configs")).expect("source directory");
  xrf_fs::write(root.join("configs").join("system.ltx"), CONFIG).expect("source file");

  let search: XraySearch = search_root(&root);

  assert_eq!(search.read_size("configs\\system.ltx"), Some(CONFIG.len() as u64));
  assert!(
    search.read_recorded_crc("configs\\system.ltx").is_none(),
    "a loose file records nothing, however readable it is"
  );
}

#[test]
fn a_checksum_is_read_through_the_mount_that_won() {
  // The loose override wins, so the archive's checksum must not answer for it.
  let scope: &str = "crc_follows_the_winner";
  let archived: XrayArchiveSource = mount(scope, &[("configs\\system.ltx", CONFIG)]);
  let loose: PathBuf =
    GeneratedResources::create_dir(&format!("archive_asset_source/{scope}/loose")).expect("override directory");

  xrf_fs::create_dir_all(loose.join("configs")).expect("override directory");
  xrf_fs::write(loose.join("configs").join("system.ltx"), PATCHED).expect("override file");

  let mut vfs: XrayVfs = XrayVfs::new();

  vfs.mount_directory("", &loose).expect("loose mount wins");
  vfs.mount("", Box::new(archived)).expect("archive mount behind it");

  let search: XraySearch = search_all(vfs);

  assert_eq!(search.read("configs\\system.ltx").expect("reads"), PATCHED);
  assert!(
    search.read_recorded_crc("configs\\system.ltx").is_none(),
    "the archive's checksum describes a payload no lookup reaches"
  );
}
