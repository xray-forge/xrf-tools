//! Tree, search and names shared by the tests.

use std::sync::Arc;

use xray_thm::ThmBumpMode;
use xrf_vfs::{XrayLookupScope, XrayMountId, XrayResolution, XraySearch, XrayVfs};

use crate::descriptor::XrayMaterialDescriptor;
use crate::fixtures::{FixtureTree, ThmFixture};
use crate::texture::XrayTextureScope;
use crate::xray_material_resolver::XrayMaterialResolver;

pub(crate) const BASE: &str = "act\\act_stalker";
pub(crate) const BUMP: &str = "act\\act_stalker_bump";
pub(crate) const COMPANION: &str = "act\\act_stalker_bump#";

pub(crate) fn search_over(vfs: impl Into<Arc<XrayVfs>>, id: XrayMountId) -> XraySearch {
  XraySearch::new(vfs).with_search_path("tree", XrayLookupScope::only([id]))
}

pub(crate) fn describe(tree: &FixtureTree) -> XrayMaterialDescriptor {
  let mut vfs: XrayVfs = XrayVfs::new();
  let id: XrayMountId = vfs.mount_directory("", tree.root()).expect("tree mounts");

  XrayMaterialResolver::describe_texture(&search_over(vfs, id), &XrayTextureScope::shared(), BASE)
}

pub(crate) fn used_bump() -> ThmFixture {
  ThmFixture::image().with_bump(ThmBumpMode::Use, BUMP)
}

pub(crate) fn bump_pair(descriptor: &XrayMaterialDescriptor) -> Option<[&str; 2]> {
  descriptor
    .bump
    .as_ref()
    .map(|bump| [bump.bump.reference.as_str(), bump.companion.reference.as_str()])
}

pub(crate) fn located_path(resolution: &XrayResolution) -> Option<&str> {
  resolution.get_asset().map(|asset| asset.get_logical_path().as_str())
}
