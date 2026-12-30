use std::path::{Path, PathBuf};
use std::sync::Arc;

use xrf_error::XrfError;

use crate::asset::{XrayAsset, XrayAssetType};
use crate::mount::XrayMountId;
use crate::path::XrayLogicalPath;
use crate::search::{XrayLookupScope, XrayResolution, XraySearch, XraySearchedSource};
use crate::source::XrayDirectorySource;
use crate::vfs::XrayVfs;
use crate::vfs::tests::fixtures::{FakeArchiveSource, directory};

fn two_roots(case: &str, first: &[&str], second: &[&str]) -> (XrayVfs, XrayMountId, XrayMountId, PathBuf, PathBuf) {
  let near: PathBuf = directory(&format!("search_{case}_near"), first);
  let far: PathBuf = directory(&format!("search_{case}_far"), second);

  let mut vfs: XrayVfs = XrayVfs::new();

  let near_id: XrayMountId = vfs.mount_directory("", &near).expect("near root mounts");
  let far_id: XrayMountId = vfs.mount_directory("", &far).expect("far root mounts");

  (vfs, near_id, far_id, near, far)
}

#[test]
fn resolves_from_the_first_step_holding_the_reference() {
  let (vfs, near_id, far_id, near, _) = two_roots(
    "first_step",
    &["textures/wpn/wpn_ak74.dds"],
    &["textures/wpn/wpn_ak74.dds", "textures/wpn/wpn_abakan.dds"],
  );

  let resolution: XrayResolution = XraySearch::new(vfs)
    .with_search_path("near", XrayLookupScope::only([near_id]))
    .with_search_path("far", XrayLookupScope::only([far_id]))
    .resolve(XrayAssetType::Dds, "wpn\\wpn_ak74")
    .expect("lookup succeeds");

  assert_eq!(resolution.get_search_path(), Some("near"));
  assert_eq!(
    resolution.get_asset().and_then(|it| it.get_root()),
    Some(near.as_path())
  );
}

#[test]
fn falls_through_to_a_later_step_when_an_earlier_one_does_not_hold_the_reference() {
  let (vfs, near_id, far_id, _, far) = two_roots(
    "fall_through",
    &["textures/wpn/wpn_ak74.dds"],
    &["textures/wpn/wpn_abakan.dds"],
  );

  let resolution: XrayResolution = XraySearch::new(vfs)
    .with_search_path("near", XrayLookupScope::only([near_id]))
    .with_search_path("far", XrayLookupScope::only([far_id]))
    .resolve(XrayAssetType::Dds, "wpn\\wpn_abakan")
    .expect("lookup succeeds");

  assert_eq!(resolution.get_search_path(), Some("far"));
  assert_eq!(resolution.get_asset().and_then(|it| it.get_root()), Some(far.as_path()));
}

#[test]
fn a_step_selecting_no_mount_does_not_end_the_search() {
  let (vfs, _, far_id, _, far) = two_roots(
    "no_mount",
    &["textures/wpn/wpn_ak74.dds"],
    &["textures/wpn/wpn_abakan.dds"],
  );

  // A root that selects no mount must not end the search ahead of the ones behind it.
  let resolution: XrayResolution = XraySearch::new(vfs)
    .with_search_path("unconfigured", XrayLookupScope::only([]))
    .with_search_path("far", XrayLookupScope::only([far_id]))
    .resolve(XrayAssetType::Dds, "wpn\\wpn_abakan")
    .expect("lookup succeeds");

  assert_eq!(resolution.get_search_path(), Some("far"));
  assert_eq!(resolution.get_asset().and_then(|it| it.get_root()), Some(far.as_path()));
}

#[test]
fn reports_no_scope_when_nothing_is_searchable() {
  let vfs: XrayVfs = XrayVfs::new();
  let search: XraySearch = XraySearch::new(vfs).with_search_path("nothing", XrayLookupScope::all());

  assert!(search.is_empty(), "a search_path over an empty vfs searches nothing");
  assert_eq!(
    search
      .resolve(XrayAssetType::Dds, "wpn\\wpn_ak74")
      .expect("lookup succeeds"),
    XrayResolution::NoScope
  );
}

#[test]
fn reports_every_searched_root_when_nothing_resolves() {
  let (vfs, near_id, far_id, near, far) = two_roots(
    "missing",
    &["textures/wpn/wpn_ak74.dds"],
    &["textures/wpn/wpn_abakan.dds"],
  );

  let resolution: XrayResolution = XraySearch::new(vfs)
    .with_search_path("near", XrayLookupScope::only([near_id]))
    .with_search_path("far", XrayLookupScope::only([far_id]))
    .resolve(XrayAssetType::Dds, "wpn\\wpn_absent")
    .expect("lookup succeeds");

  assert_eq!(
    resolution,
    XrayResolution::Missing {
      roots: vec![near.display().to_string(), far.display().to_string()]
    }
  );
}

#[test]
fn substitutes_a_fallback_reference_and_names_it() {
  let (vfs, near_id, far_id, _, far) = two_roots(
    "substituted",
    &["textures/wpn/wpn_ak74.dds"],
    &["textures/ed/ed_not_existing_texture.dds"],
  );

  let resolution: XrayResolution = XraySearch::new(vfs)
    .with_search_path("near", XrayLookupScope::only([near_id]))
    .with_search_path("far", XrayLookupScope::only([far_id]))
    .resolve_with_fallback(XrayAssetType::Dds, "wpn\\wpn_absent", "ed\\ed_not_existing_texture")
    .expect("lookup succeeds");

  assert_eq!(
    resolution,
    XrayResolution::Substituted {
      search_path: "far".into(),
      fallback: "ed\\ed_not_existing_texture".into(),
      assets: resolution.get_assets().to_vec()
    }
  );
  assert_eq!(resolution.get_asset().and_then(|it| it.get_root()), Some(far.as_path()));
}

#[test]
fn a_present_reference_is_never_substituted() {
  let (vfs, near_id, far_id, near, _) = two_roots(
    "present",
    &["textures/wpn/wpn_ak74.dds"],
    &["textures/ed/ed_not_existing_texture.dds"],
  );

  let resolution: XrayResolution = XraySearch::new(vfs)
    .with_search_path("near", XrayLookupScope::only([near_id]))
    .with_search_path("far", XrayLookupScope::only([far_id]))
    .resolve_with_fallback(XrayAssetType::Dds, "wpn\\wpn_ak74", "ed\\ed_not_existing_texture")
    .expect("lookup succeeds");

  assert_eq!(resolution.get_search_path(), Some("near"));
  assert_eq!(
    resolution.get_asset().and_then(|it| it.get_root()),
    Some(near.as_path())
  );
}

#[test]
fn a_masked_motion_reference_is_one_outcome_holding_every_match() {
  let (vfs, near_id, _, _, _) = two_roots(
    "mask",
    &[
      "meshes/wpn/wpn_ak74_hud.omf",
      "meshes/wpn/wpn_ak74_world.omf",
      "meshes/wpn/wpn_abakan_hud.omf",
    ],
    &[],
  );

  let resolution: XrayResolution = XraySearch::new(vfs)
    .with_search_path("near", XrayLookupScope::only([near_id]))
    .resolve(XrayAssetType::Omf, "wpn\\wpn_ak74_*.omf")
    .expect("lookup succeeds");

  let mut paths: Vec<&str> = resolution
    .get_assets()
    .iter()
    .map(|it| it.get_logical_path().as_str())
    .collect();

  paths.sort_unstable();

  assert_eq!(
    paths,
    ["meshes\\wpn\\wpn_ak74_hud.omf", "meshes\\wpn\\wpn_ak74_world.omf"]
  );
}

#[test]
fn reads_a_located_asset_and_a_path_through_the_searched_vfs() {
  let mut vfs: XrayVfs = XrayVfs::new();

  let id: XrayMountId = vfs
    .mount(
      "",
      Box::new(FakeArchiveSource::new("volume", &["meshes/wpn/wpn_ak74.ogf"])),
    )
    .expect("archive mounts");

  let search: XraySearch = XraySearch::new(vfs).with_search_path("volume", XrayLookupScope::only([id]));

  let resolution: XrayResolution = search
    .resolve(XrayAssetType::Ogf, "wpn\\wpn_ak74")
    .expect("lookup succeeds");

  let asset: &XrayAsset = resolution.get_asset().expect("model resolves");

  assert_eq!(
    search.read_asset(asset).expect("bytes are readable"),
    b"volume".to_vec()
  );
  assert_eq!(
    search.read("meshes\\wpn\\wpn_ak74.ogf").expect("the path reads"),
    b"volume".to_vec()
  );
  assert!(
    matches!(
      search.read("meshes\\wpn\\wpn_absent.ogf"),
      Err(XrfError::NotFound { .. })
    ),
    "a path no search_path holds reads as not found"
  );
}

#[test]
fn finds_an_exact_logical_path_in_step_order() {
  let (vfs, near_id, far_id, near, _) = two_roots(
    "find",
    &["textures/wpn/wpn_ak74.dds"],
    &["textures/wpn/wpn_ak74.dds", "textures/wpn/wpn_abakan.dds"],
  );

  let search: XraySearch = XraySearch::new(vfs)
    .with_search_path("near", XrayLookupScope::only([near_id]))
    .with_search_path("far", XrayLookupScope::only([far_id]));

  let found: Option<XrayAsset> = search.find("textures\\wpn\\wpn_ak74.dds").expect("lookup succeeds");

  assert_eq!(found.as_ref().and_then(|it| it.get_root()), Some(near.as_path()));
  assert_eq!(
    search.find("textures\\wpn\\wpn_absent.dds").expect("lookup succeeds"),
    None,
    "an exact path that no search_path holds is absent, not an error"
  );
}

// Breakables are compiled beside their level, as `levels\l01_escape\meshes\brkbl#48.ogf`, and the engine's `$level$`
// finds them before the shared meshes.
#[test]
fn finds_a_reference_of_a_kind_beside_a_directory() {
  let (vfs, near_id, _, _, _) = two_roots(
    "beside",
    &["levels/l01_escape/meshes/brkbl#48.ogf", "meshes/brkbl#48.ogf"],
    &[],
  );
  let search: XraySearch = XraySearch::new(vfs).with_search_path("near", XrayLookupScope::only([near_id]));
  let level: XrayLogicalPath = XrayLogicalPath::new("levels\\l01_escape").expect("a level path");

  let beside: XrayResolution = search
    .locate_beside(&level, XrayAssetType::Ogf, "meshes\\brkbl#48")
    .expect("lookup succeeds");

  assert_eq!(
    beside.get_asset().map(|it| it.get_logical_path().as_str()),
    Some("levels\\l01_escape\\meshes\\brkbl#48.ogf")
  );
  assert!(
    search
      .locate_beside(&level, XrayAssetType::Ogf, "meshes\\absent")
      .expect("lookup succeeds")
      .get_asset()
      .is_none()
  );
  assert!(
    search.locate_beside(&level, XrayAssetType::Level, "level").is_err(),
    "a kind with no home has no path below it to join"
  );
}

#[test]
fn finds_the_first_of_several_files_in_the_highest_priority_root_with_any() {
  let (vfs, near_id, far_id, near, far) = two_roots(
    "first_of",
    &["meshes/box.gltf", "meshes/box.ogf"],
    &["meshes/box.glb", "meshes/crate.ogf"],
  );
  let list = |name: &str| -> Vec<XrayLogicalPath> {
    ["glb", "gltf", "ogf"]
      .iter()
      .map(|it| XrayLogicalPath::new(&format!("meshes\\{name}.{it}")).expect("a path"))
      .collect()
  };
  let vfs: Arc<XrayVfs> = Arc::new(vfs);
  let split: XraySearch = XraySearch::new(Arc::clone(&vfs))
    .with_search_path("near", XrayLookupScope::only([near_id]))
    .with_search_path("far", XrayLookupScope::only([far_id]));
  let stacked: XraySearch = XraySearch::new(vfs).with_search_path("both", XrayLookupScope::only([near_id, far_id]));

  for search in [split, stacked] {
    let find = |name: &str| -> Option<(String, PathBuf)> {
      let asset: XrayAsset = search.find_first(&list(name))?;

      Some((asset.get_logical_path().to_string(), asset.get_root()?.to_path_buf()))
    };

    assert_eq!(find("box"), Some((String::from("meshes\\box.gltf"), near.clone())));
    assert_eq!(find("crate"), Some((String::from("meshes\\crate.ogf"), far.clone())));
    assert_eq!(find("absent"), None);
  }
}

#[test]
fn lists_assets_of_a_kind_once_per_identity_with_the_earlier_step_winning() {
  let (vfs, near_id, far_id, near, far) = two_roots(
    "list",
    &["meshes/wpn/wpn_ak74.ogf", "textures/wpn/wpn_ak74.dds"],
    &["meshes/wpn/wpn_ak74.ogf", "meshes/wpn/wpn_abakan.ogf"],
  );

  let assets: Vec<XrayAsset> = XraySearch::new(vfs)
    .with_search_path("near", XrayLookupScope::only([near_id]))
    .with_search_path("far", XrayLookupScope::only([far_id]))
    .list_assets(XrayAssetType::Ogf);

  let mut listed: Vec<(&str, Option<&Path>)> = assets
    .iter()
    .map(|it| (it.get_logical_path().as_str(), it.get_root()))
    .collect();

  listed.sort_unstable();

  assert_eq!(
    listed,
    [
      ("meshes\\wpn\\wpn_abakan.ogf", Some(far.as_path())),
      ("meshes\\wpn\\wpn_ak74.ogf", Some(near.as_path())),
    ],
    "the shadowed copy is omitted and the texture is not a model"
  );
}

#[test]
fn lists_the_sources_it_searches_in_search_order_and_once_each() {
  let (vfs, near_id, far_id, near, far) = two_roots(
    "sources",
    &["textures/wpn/wpn_ak74.dds"],
    &["textures/wpn/wpn_ak74.dds", "textures/wpn/wpn_abakan.dds"],
  );

  // Two search paths select the far root, as when one root sits inside another.
  let search: XraySearch = XraySearch::new(vfs)
    .with_search_path("near", XrayLookupScope::only([near_id]))
    .with_search_path("far", XrayLookupScope::only([far_id]))
    .with_search_path("fallback", XrayLookupScope::only([far_id]));

  let sources: Vec<XraySearchedSource<'_>> = search.list_sources();

  assert_eq!(
    sources
      .iter()
      .map(|source| (source.search_path, source.mount.get_source().get_root_path()))
      .collect::<Vec<(&str, &Path)>>(),
    [("near", near.as_path()), ("far", far.as_path())],
    "a mount two search_paths select is listed once, under the search_path that reaches it first"
  );

  assert_eq!(
    sources[1].mount.get_source().count_entries(),
    2,
    "each source says how much it holds before anything in front of it shadows one"
  );

  assert_eq!(
    sources
      .iter()
      .map(|source| source.mount.get_origin())
      .collect::<Vec<Option<&str>>>(),
    [None, None],
    "a mount made by hand is named by no plan"
  );
}

#[test]
fn a_path_under_an_ignored_prefix_is_ignored_rather_than_absent() {
  let root: PathBuf = directory("search_ignored", &["configs/wip/draft.ltx", "configs/system.ltx"]);
  let mut vfs: XrayVfs = XrayVfs::new();

  vfs
    .mount(
      "",
      Box::new(XrayDirectorySource::read_ignoring(&root, &[String::from("configs\\wip")]).expect("the tree indexes")),
    )
    .expect("the tree mounts");

  let search: XraySearch = XraySearch::new(vfs).with_search_path("root", XrayLookupScope::all());

  for (path, is_ignored) in [
    ("configs\\wip\\draft.ltx", true),
    ("configs\\system.ltx", false),
    ("configs\\absent.ltx", false),
  ] {
    assert_eq!(search.is_ignored(path).expect("a valid path"), is_ignored, "{path}");
  }

  assert!(search.find("configs\\wip\\draft.ltx").expect("a valid path").is_none());
}
