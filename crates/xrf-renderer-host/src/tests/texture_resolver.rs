use std::path::PathBuf;

use xrf_material::XrayTextureScope;
use xrf_renderer_contract::get_texture_name;
use xrf_testing::GeneratedResources;
use xrf_vfs::{XrayLogicalPath, XrayMountMode, XrayRoots, XraySearch, XrayTransaction, XrayVfsHost};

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

/// A level's texture found in the shared tree, or nowhere, resolves in the tree's scope, which every source over the
/// same roots states for it, and one beside the level in the level's own: from the first ask on, and as it is read again
/// once its file changed.
#[test]
fn states_the_shared_trees_scope_for_a_texture_found_there() {
  let root: PathBuf = GeneratedResources::path("render/texture_scopes");

  let _ = xrf_fs::remove_dir_all(&root);

  for file in [
    "textures\\wood.dds",
    "levels\\zaton\\map.dds",
    "levels\\jupiter\\map.dds",
  ] {
    let path: PathBuf = file.split('\\').fold(root.clone(), |path, part| path.join(part));

    xrf_fs::create_dir_all(path.parent().expect("a directory")).expect("tree made");
    xrf_fs::write(&path, "texels").expect("the file");
  }

  let host: XrayVfsHost = XrayVfsHost::default();
  let roots: XrayRoots = XrayRoots::one(root, XrayMountMode::Directory);
  let level = |directory: &str| -> TextureResolver {
    TextureResolver::new(
      roots.clone(),
      XrayTextureScope::of_level(XrayLogicalPath::new(directory).expect("a level directory")),
      [],
    )
  };
  let (zaton, jupiter): (TextureResolver, TextureResolver) = (level("levels\\zaton"), level("levels\\jupiter"));
  let shared: TextureResolver = TextureResolver::new(roots.clone(), XrayTextureScope::shared(), []);

  for _ in 0..2 {
    assert_eq!(zaton.get_texture_scope(&host, "wood"), zaton.get_shared_key());
    assert_eq!(jupiter.get_texture_scope(&host, "wood"), zaton.get_shared_key());
    assert_eq!(shared.get_texture_scope(&host, "wood"), zaton.get_shared_key());
    assert_eq!(zaton.get_texture_scope(&host, "gone"), zaton.get_shared_key());
    assert_ne!(zaton.get_texture_scope(&host, "map"), zaton.get_shared_key());
    assert_ne!(
      zaton.get_texture_scope(&host, "map"),
      jupiter.get_texture_scope(&host, "map")
    );

    // Its file changed, so it is looked for again.
    zaton.forget(&["wood", "map"].map(get_texture_name));
  }
}

/// A loose texture has its file's stamp before its first read, the one a load records and a later check compares, so an
/// unchanged file is not read again. One found nowhere has none.
#[test]
fn stamps_a_file_not_read_yet() {
  let root: PathBuf = GeneratedResources::path("render/texture_stamps");

  let _ = xrf_fs::remove_dir_all(&root);

  xrf_fs::create_dir_all(root.join("textures")).expect("tree made");
  xrf_fs::write(root.join("textures").join("wood.dds"), "texels").expect("the file");

  let host: XrayVfsHost = XrayVfsHost::default();
  let roots: XrayRoots = XrayRoots::one(root, XrayMountMode::Directory);
  let resolver: TextureResolver = TextureResolver::new(roots, XrayTextureScope::shared(), []);
  let stamp: Option<u64> = resolver.get_stamp(&host, "wood");

  assert!(stamp.is_some());

  resolver.read(&host, "wood").expect("the read");

  assert_eq!(resolver.get_stamp(&host, "wood"), stamp);
  assert_eq!(resolver.get_stamp(&host, "gone"), None);
}
