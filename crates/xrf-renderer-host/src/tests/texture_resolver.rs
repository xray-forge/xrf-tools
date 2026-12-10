use std::fs;
use std::path::PathBuf;

use xrf_material::XrayTextureScope;
use xrf_renderer_contract::get_texture_name;
use xrf_testing::GeneratedResources;
use xrf_vfs::{XrayMountMode, XrayRoots, XraySearch, XrayTransaction, XrayVfsHost};

use crate::texture::texture_resolver::TextureResolver;

const REFERENCE: &str = "prop\\prop_fence";

/// A resolved reference, including a miss, stays cached until its file name is forgotten; the next read then sees new
/// files.
#[test]
fn resolves_a_reference_once_and_again_after_forget() {
  let root: PathBuf = GeneratedResources::path("render/texture_resolver");

  let _ = fs::remove_dir_all(&root);

  fs::create_dir_all(&root).expect("tree made");

  let host: XrayVfsHost = XrayVfsHost::default();
  let roots: XrayRoots = XrayRoots::one(root, XrayMountMode::Directory);
  let resolver: TextureResolver = TextureResolver::new(roots.clone(), XrayTextureScope::shared(), []);

  assert_eq!(resolver.read(&host, REFERENCE).expect("the read"), None);

  let search: XraySearch = host.search(&roots).expect("the tree mounts");

  host
    .commit(
      &XrayTransaction::new(&search)
        .with_write("textures\\prop\\prop_fence.dds", "texels")
        .expect("the write"),
    )
    .expect("the write commits");

  assert_eq!(
    resolver.read(&host, REFERENCE).expect("the read"),
    None,
    "what was found for it is kept"
  );

  resolver.forget(&[get_texture_name(REFERENCE)]);

  assert_eq!(
    resolver.read(&host, REFERENCE).expect("the read"),
    Some(b"texels".to_vec())
  );
}
