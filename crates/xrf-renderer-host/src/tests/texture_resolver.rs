use std::path::PathBuf;

use xrf_material::XrayTextureScope;
use xrf_renderer_contract::get_texture_name;
use xrf_testing::GeneratedResources;
use xrf_vfs::{XrayLogicalPath, XrayMountMode, XrayRoots, XraySearch, XrayTransaction, XrayVfsHost};

use crate::texture::resolved_texture::ResolvedTexture;
use crate::texture::texture_resolver::TextureResolver;

const REFERENCE: &str = "prop\\prop_fence";

/// A resolved reference, including a miss, stays cached until its file name is forgotten; the next read then sees new
/// files.
#[test]
fn resolves_a_reference_once_and_again_after_forget() {
  let root: PathBuf = GeneratedResources::path("render/texture_resolver");

  let _ = xrf_fs::remove_dir_all(&root);

  xrf_fs::create_dir_all(&root).expect("tree made");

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

/// A level's texture found in the shared tree, or nowhere, resolves in the tree's scope, which every source over the same
/// roots states for it; one beside the level, or not looked for yet, in the level's own.
#[test]
fn states_the_shared_trees_scope_for_a_texture_found_there() {
  let roots: XrayRoots = XrayRoots::one(
    GeneratedResources::path("render/texture_scopes"),
    XrayMountMode::Directory,
  );
  let level = |directory: &str, known: &[(&str, Option<&str>)]| -> TextureResolver {
    TextureResolver::new(
      roots.clone(),
      XrayTextureScope::of_level(XrayLogicalPath::new(directory).expect("a level directory")),
      known.iter().map(|(reference, logical_path)| ResolvedTexture {
        reference: (*reference).to_owned(),
        logical_path: logical_path.map(str::to_owned),
      }),
    )
  };
  let zaton: TextureResolver = level(
    "levels\\zaton",
    &[
      ("wood", Some("textures\\wood.dds")),
      ("map", Some("levels\\zaton\\map.dds")),
      ("gone", None),
    ],
  );
  let jupiter: TextureResolver = level(
    "levels\\jupiter",
    &[
      ("wood", Some("textures\\wood.dds")),
      ("map", Some("levels\\jupiter\\map.dds")),
    ],
  );
  let shared: TextureResolver = TextureResolver::new(roots.clone(), XrayTextureScope::shared(), []);

  assert_eq!(zaton.get_texture_scope("wood"), jupiter.get_texture_scope("wood"));
  assert_eq!(zaton.get_texture_scope("wood"), shared.get_texture_scope("wood"));
  assert_eq!(zaton.get_texture_scope("gone"), zaton.get_shared_key());
  assert_ne!(zaton.get_texture_scope("map"), jupiter.get_texture_scope("map"));
  assert_ne!(zaton.get_texture_scope("map"), zaton.get_shared_key());
  assert_ne!(zaton.get_texture_scope("unlooked"), zaton.get_shared_key());
}
