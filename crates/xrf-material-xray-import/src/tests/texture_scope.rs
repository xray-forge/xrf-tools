use std::path::PathBuf;

use xrf_testing::GeneratedResources;
use xrf_vfs::{XrayLogicalPath, XrayLookupScope, XrayMountId, XraySearch, XrayVfs};

use crate::texture::XrayTextureScope;

const TREE: &str = "xrf_material_xray_import/texture_scope";

#[test]
fn a_texture_resolves_beside_the_level_before_the_shared_tree() {
  let root: PathBuf = GeneratedResources::create_dir(TREE).expect("the tree's root is creatable");

  for path in [
    "textures/act/act_stalker.dds",
    "textures/prop/prop_fence.dds",
    "levels/k00_marsh/act/act_stalker.dds",
  ] {
    GeneratedResources::write(&format!("{TREE}/{path}"), path).expect("a texture is writable");
  }

  let mut vfs: XrayVfs = XrayVfs::new();
  let id: XrayMountId = vfs.mount_directory("", &root).expect("tree mounts");
  let search: XraySearch = XraySearch::new(vfs).with_search_path("tree", XrayLookupScope::only([id]));
  let scope: XrayTextureScope =
    XrayTextureScope::of_level(XrayLogicalPath::new("levels\\k00_marsh").expect("a level directory"));

  assert_eq!(
    scope.locate_texture(&search, "act\\act_stalker").as_deref(),
    Some("levels\\k00_marsh\\act\\act_stalker.dds")
  );
  assert_eq!(
    scope.locate_texture(&search, "prop\\prop_fence").as_deref(),
    Some("textures\\prop\\prop_fence.dds")
  );
  assert_eq!(
    XrayTextureScope::shared()
      .locate_texture(&search, "act\\act_stalker")
      .as_deref(),
    Some("textures\\act\\act_stalker.dds")
  );
}
