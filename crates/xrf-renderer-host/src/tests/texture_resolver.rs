use std::path::PathBuf;

use xrf_material::XrayTextureScope;
use xrf_renderer_contract::get_texture_name;
use xrf_testing::GeneratedResources;
use xrf_vfs::{XrayLogicalPath, XrayMountMode, XrayRoots, XraySearch, XrayTransaction, XrayVfsHost};

use crate::texture::texture_resolver::TextureResolver;

const REFERENCE: &str = "prop\\prop_fence";

#[test]
fn finds_a_sequence_by_any_spelling_and_again_after_forget() {
  let root: PathBuf = GeneratedResources::path("render/texture_sequences");

  let _ = xrf_fs::remove_dir_all(&root);

  xrf_fs::create_dir_all(root.join("textures")).expect("tree made");
  xrf_fs::write(root.join("textures").join("flame.seq"), "10\r\nflame_01\r\n").expect("the list");

  let host: XrayVfsHost = XrayVfsHost::default();
  let resolver: TextureResolver = TextureResolver::new(
    XrayRoots::one(root, XrayMountMode::Directory),
    XrayTextureScope::shared(),
    [],
  );

  assert!(resolver.is_sequence(&host, "flame"));
  assert!(resolver.is_sequence(&host, "flame.tga"));
  assert!(!resolver.is_sequence(&host, "wood"));

  resolver.forget(&[get_texture_name("flame.tga")]);

  assert!(resolver.is_sequence(&host, "flame"));
}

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

    // Forgets both, as after a file change, so they are resolved again.
    zaton.forget(&["wood", "map"].map(get_texture_name));
  }
}

/// The stamp must not depend on a first read, or an unchanged file would be read again.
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
