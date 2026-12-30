//! Fixture trees, scratch directories and pictures for the textures tests.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use xray_thm::{ThmBumpMode, ThmFile};
use xrf_dds::{DdsEncoding, DdsMipChain, DdsMipmaps, ImageFormat, Quality};
use xrf_editor_core::assets::FileStamp;
use xrf_image::{Rgba, RgbaImage};
use xrf_material_xray_import::fixtures::{FixtureTree, ThmFixture};
use xrf_testing::GeneratedResources;
use xrf_vfs::{
  XrayAsset, XrayAssetContainer, XrayAssetType, XrayLogicalPath, XrayLookupScope, XrayMountId, XrayMountMode,
  XrayRoots, XraySearch, XrayVfs,
};

use crate::browse::{TextureCatalog, TextureCatalogMode, TextureEntry, TextureMaterialSummary};
use crate::describe::TextureSource;
use crate::edit::TextureSaveTarget;

/// Reference of the texture most tests start from.
pub(crate) const BASE: &str = "ston\\ston_beton05";
pub(crate) const BUMP: &str = "ston\\ston_beton05_bump";
pub(crate) const COMPANION: &str = "ston\\ston_beton05_bump#";

/// Mounts a tree and returns its VFS and mount id.
pub(crate) fn mount(tree: &FixtureTree) -> (XrayVfs, XrayMountId) {
  let mut vfs: XrayVfs = XrayVfs::new();
  let id: XrayMountId = vfs.mount_directory("", tree.root()).expect("tree mounts");

  (vfs, id)
}

pub(crate) fn search_over(vfs: impl Into<Arc<XrayVfs>>, id: XrayMountId) -> XraySearch {
  XraySearch::new(vfs).with_search_path("tree", XrayLookupScope::only([id]))
}

pub(crate) fn roots_of(tree: &FixtureTree) -> XrayRoots {
  XrayRoots::one(tree.root().to_path_buf(), XrayMountMode::Directory)
}

pub(crate) fn catalog(tree: &FixtureTree) -> TextureCatalog {
  let (vfs, id) = mount(tree);

  TextureCatalog::list(&search_over(vfs, id), roots_of(tree), TextureCatalogMode::Roots)
}

/// Runs the sweep over every descriptor of a tree, as the command does.
pub(crate) fn sweep(tree: &FixtureTree) -> Vec<TextureMaterialSummary> {
  let (vfs, id) = mount(tree);
  let search: XraySearch = search_over(vfs, id);

  TextureMaterialSummary::sweep(&search, &search.list_assets(XrayAssetType::Thm))
}

pub(crate) fn entry<'a>(catalog: &'a TextureCatalog, reference: &str) -> &'a TextureEntry {
  catalog
    .entries
    .iter()
    .find(|entry| entry.reference == reference)
    .unwrap_or_else(|| panic!("catalog lists '{reference}'"))
}

pub(crate) fn summary<'a>(summaries: &'a [TextureMaterialSummary], reference: &str) -> &'a TextureMaterialSummary {
  summaries
    .iter()
    .find(|summary| summary.reference == reference)
    .unwrap_or_else(|| panic!("sweep describes '{reference}'"))
}

/// Creates a tree with a declared bump pair that resolves.
pub(crate) fn bumped_tree(case: &str) -> FixtureTree {
  FixtureTree::new(&format!("textures_{case}"))
    .with_texture(BASE)
    .with_texture(BUMP)
    .with_texture(COMPANION)
    .with_descriptor(BASE, &ThmFixture::image().with_bump(ThmBumpMode::Use, BUMP))
}

/// Creates a fixture tree the VFS accepts as an X-Ray root, which needs a `meshes` directory beside its textures.
pub(crate) fn implied_root_tree(case: &str) -> FixtureTree {
  let tree: FixtureTree = FixtureTree::new(&format!("textures_{case}")).with_texture(BASE);

  xrf_fs::create_dir_all(tree.root().join("meshes")).expect("meshes directory");

  tree
}

pub(crate) fn file_source(path: PathBuf) -> TextureSource {
  TextureSource::File {
    path: path.display().to_string(),
  }
}

/// Creates a scratch directory per case for tests that write files.
pub(crate) fn editing_directory(case: &str) -> PathBuf {
  create_scratch_directory("textures_editing", case)
}

/// Creates a scratch directory outside every X-Ray root, for standalone files.
pub(crate) fn loose_directory(case: &str) -> PathBuf {
  create_scratch_directory("textures_standalone", case)
}

/// Returns the save target of a file, stamped as it is now.
pub(crate) fn target(path: &Path) -> TextureSaveTarget {
  TextureSaveTarget {
    path: path.display().to_string(),
    expected: FileStamp::read(path).expect("stamp is readable"),
  }
}

pub(crate) fn read_descriptor(path: &Path) -> ThmFile {
  ThmFile::read_from_path(&path).expect("written descriptor parses")
}

/// Returns a loose asset below `root`, as the VFS reports it.
pub(crate) fn loose_asset(root: &Path, relative: &str) -> XrayAsset {
  XrayAsset::new(
    XrayLogicalPath::new(relative).expect("logical path"),
    XrayAssetContainer::Directory {
      root: root.to_path_buf(),
      relative_path: PathBuf::from(relative.replace('\\', "/")),
    },
  )
}

/// Creates a picture with detail in every channel and one fully transparent half, so a lossy encode loses something.
pub(crate) fn source_image(size: u32) -> RgbaImage {
  RgbaImage::from_fn(size, size, |x, y| {
    Rgba([
      (x * 7 + y * 13) as u8,
      (x * 31 + y * 3) as u8,
      (x * 17) as u8,
      if x < size / 2 { 0 } else { u8::MAX },
    ])
  })
}

/// Encodes a real uncompressed DDS file.
pub(crate) fn encode_dds(size: u32) -> Vec<u8> {
  let base: RgbaImage = RgbaImage::from_fn(size, size, |x, y| Rgba([(x * 8) as u8, (y * 8) as u8, 0, u8::MAX]));

  DdsEncoding::new(ImageFormat::Rgba8Unorm, Quality::Fast)
    .encode(&DdsMipChain::build(base, DdsMipmaps::Disabled).expect("chain"))
    .expect("encode")
    .write_to_bytes()
    .expect("bytes")
}

/// Creates an empty scratch directory, removing what an earlier run left.
fn create_scratch_directory(prefix: &str, case: &str) -> PathBuf {
  let root: PathBuf = GeneratedResources::path(&format!("{prefix}/{case}"));

  let _ = xrf_fs::remove_dir_all(&root);

  xrf_fs::create_dir_all(&root).expect("case directory");

  root
}
