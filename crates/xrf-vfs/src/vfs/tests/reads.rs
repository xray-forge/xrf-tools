//! Reading an asset from the mount that resolved it, and planning one source twice.

use std::path::PathBuf;

use xrf_error::XrfError;

use crate::asset::XrayAsset;
use crate::mount::{XrayMountId, XrayMountPlan, XrayOpenedSources};
use crate::path::XrayLogicalPath;
use crate::search::XrayLookupScope;
use crate::vfs::XrayVfs;
use crate::vfs::tests::fixtures::directory;

#[test]
fn reads_an_asset_from_the_source_that_resolved_it() {
  let root: PathBuf = directory("read_asset", &["configs/system.ltx"]);
  let mut vfs: XrayVfs = XrayVfs::new();

  vfs.mount_directory("", &root).expect("root mounts");

  let asset: XrayAsset = vfs
    .find_in(&XrayLookupScope::all(), "configs\\system.ltx")
    .expect("lookup")
    .expect("resolves");

  // The fixture writes the tree's name into each file, so the bytes show which source answered.
  assert_eq!(vfs.read_asset_bytes(&asset).expect("reads"), b"read_asset");
}

#[test]
fn reading_an_asset_from_another_vfs_is_not_found_rather_than_wrong_bytes() {
  // This VFS does not hold the asset's container, and must not answer with its own copy instead.
  let other: PathBuf = directory("read_asset_foreign", &["configs/system.ltx"]);
  let mut elsewhere: XrayVfs = XrayVfs::new();

  elsewhere.mount_directory("", &other).expect("root mounts");

  let asset: XrayAsset = elsewhere
    .find_in(&XrayLookupScope::all(), "configs\\system.ltx")
    .expect("lookup")
    .expect("resolves");

  assert!(XrayVfs::new().read_asset_bytes(&asset).is_err());
}

#[test]
fn reads_an_asset_from_the_mount_of_its_root_that_holds_it() {
  // The two mounts share a root path, so the asset must be read through the base it was found under.
  let root: PathBuf = directory("read_asset_rebased", &["configs/system.ltx", "system.ltx"]);
  let mut vfs: XrayVfs = XrayVfs::new();

  vfs.mount_directory("", &root).expect("root mounts");
  vfs.mount_directory("other", &root).expect("root mounts at a base");

  xrf_fs::write(root.join("system.ltx"), b"based").expect("the based copy is written");

  let asset: XrayAsset = vfs
    .find_in(&XrayLookupScope::all(), "other\\system.ltx")
    .expect("lookup")
    .expect("resolves");

  assert_eq!(vfs.read_asset_bytes(&asset).expect("reads"), b"based");

  let missing: XrayAsset = XrayAsset::new(
    XrayLogicalPath::new("other\\absent.ltx").expect("valid path"),
    asset.get_container().clone(),
  );

  assert!(
    vfs
      .read_asset_bytes(&missing)
      .is_err_and(|error| matches!(error, XrfError::NotFound { .. })),
    "a path no mount of the root holds is absent"
  );
}

#[test]
fn planning_the_same_source_twice_reuses_its_mount() {
  // Planning the same root again must not walk it again or add a mount.
  let root: PathBuf = directory("plan_reuse", &["textures/wpn/wpn_ak74.dds"]);
  let plan: XrayMountPlan = XrayMountPlan::root(&root).expect("plan");
  let mut vfs: XrayVfs = XrayVfs::new();

  let first: Vec<XrayMountId> = vfs
    .mount_plan(&plan, &mut XrayOpenedSources::default())
    .expect("first mount");
  let second: Vec<XrayMountId> = vfs
    .mount_plan(&plan, &mut XrayOpenedSources::default())
    .expect("second mount");

  assert_eq!(first, second, "the same mount answers both plans");
  assert_eq!(vfs.get_mounts().len(), 1, "planning twice does not append a duplicate");
}
