//! Collisions within one mount, ignored prefixes and skipped sources.

use std::path::PathBuf;

use xrf_testing::GeneratedTree;

use crate::mount::XrayMountPlan;
use crate::path::{XrayCollisionSite, XrayLogicalPath, XrayPathCollision};
use crate::search::{XrayLookupScope, XraySearch};
use crate::source::XraySourceKind;
use crate::vfs::XrayVfs;
use crate::vfs::tests::fixtures::FakeArchiveSource;

fn search_all(vfs: XrayVfs) -> XraySearch {
  XraySearch::new(vfs).with_search_path("all", XrayLookupScope::all())
}

fn tree(name: &str, files: &[&str]) -> PathBuf {
  GeneratedTree::fill_with(&format!("xray_vfs_collisions/{name}"), files, "payload").expect("tree is creatable")
}

#[test]
fn reports_collisions_from_every_mount_in_scope() {
  // A case-insensitive filesystem cannot hold two paths differing only by case, so a source double reports them.
  let mut vfs: XrayVfs = XrayVfs::new();

  vfs
    .mount("", Box::new(FakeArchiveSource::new("clean", &["configs/system.ltx"])))
    .expect("clean mounts");
  vfs
    .mount(
      "",
      Box::new(
        FakeArchiveSource::new("clashing", &["textures/wpn/wpn_ak74.dds"]).with_collision(XrayPathCollision {
          kept: XrayCollisionSite::Loose(PathBuf::from("C:\\tree\\textures\\wpn\\wpn_ak74.dds")),
          logical_path: XrayLogicalPath::new("textures\\wpn\\wpn_ak74.dds").expect("valid logical path"),
          unreachable: XrayCollisionSite::Loose(PathBuf::from("C:\\tree\\textures\\Wpn\\wpn_ak74.dds")),
        }),
      ),
    )
    .expect("clashing mounts");

  let search: XraySearch = search_all(vfs);
  let collisions: Vec<XrayPathCollision> = search.list_collisions();

  assert_eq!(collisions.len(), 1, "reported once, from the mount that holds it");
  assert_eq!(collisions[0].logical_path.as_str(), "textures\\wpn\\wpn_ak74.dds");
  assert!(
    search.find("textures\\wpn\\wpn_ak74.dds").expect("lookup").is_some(),
    "resolution is unaffected: one of the two still answers"
  );
}

#[test]
fn a_clean_mount_reports_nothing() {
  let root: PathBuf = tree("clean", &["textures/wpn/wpn_ak74.dds", "configs/system.ltx"]);
  let vfs: XrayVfs = XrayVfs::from_plan(&XrayMountPlan::root(&root).expect("plan")).expect("mounts");

  assert!(search_all(vfs).list_collisions().is_empty());

  let _ = xrf_fs::remove_dir_all(root);
}

#[test]
fn an_ignored_prefix_is_absent_from_the_mount() {
  let root: PathBuf = tree(
    "ignored",
    &[
      "textures/wpn/wpn_ak74.dds",
      "textures/wip/draft.dds",
      "configs/system.ltx",
    ],
  );

  let plan: XrayMountPlan = XrayMountPlan::root(&root)
    .expect("plan")
    .ignoring(&[String::from("textures\\wip")])
    .expect("prefix is valid");
  let vfs: XrayVfs = XrayVfs::from_plan(&plan).expect("mounts");
  let scope: XrayLookupScope = XrayLookupScope::all();

  assert!(
    vfs
      .find_in(&scope, "textures\\wip\\draft.dds")
      .expect("lookup")
      .is_none()
  );
  assert!(
    vfs
      .find_in(&scope, "textures\\wpn\\wpn_ak74.dds")
      .expect("lookup")
      .is_some(),
    "only the named prefix is omitted"
  );
  assert_eq!(vfs.list_entries_in(&scope).len(), 2);

  let _ = xrf_fs::remove_dir_all(root);
}

#[test]
fn ignoring_matches_on_component_boundaries() {
  // `textures\wip` must not omit `textures\wipers`.
  let root: PathBuf = tree(
    "ignored_boundary",
    &["textures/wip/draft.dds", "textures/wipers/blade.dds"],
  );

  let plan: XrayMountPlan = XrayMountPlan::root(&root)
    .expect("plan")
    .ignoring(&[String::from("textures\\wip")])
    .expect("prefix is valid");
  let vfs: XrayVfs = XrayVfs::from_plan(&plan).expect("mounts");

  assert_eq!(
    vfs
      .list_entries_in(&XrayLookupScope::all())
      .iter()
      .map(|entry| entry.get_logical_path().to_string())
      .collect::<Vec<_>>(),
    vec![String::from("textures\\wipers\\blade.dds")]
  );

  let _ = xrf_fs::remove_dir_all(root);
}

#[test]
fn rejects_an_ignored_prefix_that_is_not_a_logical_path() {
  let root: PathBuf = tree("ignored_invalid", &["configs/system.ltx"]);

  assert!(
    XrayMountPlan::root(&root)
      .expect("plan")
      .ignoring(&[String::from("configs\\..\\textures")])
      .is_err()
  );

  let _ = xrf_fs::remove_dir_all(root);
}

#[test]
fn a_source_that_cannot_be_opened_is_recorded_rather_than_silently_dropped() {
  // A skipped source must be reported, or its assets would look like missing content.
  let root: PathBuf = tree("skipped", &["configs/system.ltx"]);
  let absent: PathBuf = root.join("nonexistent-volumes");

  let plan: XrayMountPlan = XrayMountPlan::root(&root)
    .expect("plan")
    .with_kind(&absent, "", "$arch_dir$", XraySourceKind::Archive)
    .expect("archive planned");

  let vfs: XrayVfs = XrayVfs::from_plan(&plan).expect("the readable mount still opens");

  assert_eq!(vfs.get_mounts().len(), 1, "only the directory mounted");
  assert_eq!(vfs.get_skipped_mounts().len(), 1);
  assert_eq!(vfs.get_skipped_mounts()[0].origin, "$arch_dir$");
  assert_eq!(vfs.get_skipped_mounts()[0].path, absent);
  assert!(
    !vfs.get_skipped_mounts()[0].reason.is_empty(),
    "the reason is what a report shows a person"
  );

  assert!(
    vfs
      .find_in(&XrayLookupScope::all(), "configs\\system.ltx")
      .expect("lookup")
      .is_some()
  );

  let _ = xrf_fs::remove_dir_all(root);
}

#[test]
fn enumeration_is_ordered_by_logical_path() {
  // Entries are inserted out of order; the listing must sort them.
  let mut vfs: XrayVfs = XrayVfs::new();

  vfs
    .mount(
      "",
      Box::new(FakeArchiveSource::new(
        "unordered",
        &[
          "textures\\wpn\\wpn_ak74.dds",
          "configs\\system.ltx",
          "meshes\\actors\\stalker.ogf",
        ],
      )),
    )
    .expect("mounts");

  let ordered: Vec<String> = vfs
    .list_entries_in(&XrayLookupScope::all())
    .into_iter()
    .map(|entry| entry.get_logical_path().to_string())
    .collect();

  assert_eq!(
    ordered,
    vec![
      "configs\\system.ltx",
      "meshes\\actors\\stalker.ogf",
      "textures\\wpn\\wpn_ak74.dds",
    ]
  );
}
