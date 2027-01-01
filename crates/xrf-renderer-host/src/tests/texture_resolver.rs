use std::path::PathBuf;

use xrf_dds::DdsFile;
use xrf_error::XrfResult;
use xrf_gltf::GltfFormat;
use xrf_image::{PngFile, Rgba, RgbaImage};
use xrf_material_xray_import::XrayTextureScope;
use xrf_model_gltf_import::fixtures::{GltfImageFixture, GltfPartFixture};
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
fn makes_a_texture_of_a_picture_that_a_model_brings() -> XrfResult {
  let root: PathBuf = GeneratedResources::create_dir("render/texture_model_images")?;
  let models: PathBuf = root.join("models");
  let picture: Vec<u8> = PngFile::encode(&RgbaImage::from_pixel(6, 3, Rgba([200, 100, 50, 30])))?.bytes;
  let write = |name: &str, image: GltfImageFixture| -> XrfResult {
    let part: GltfPartFixture = GltfPartFixture {
      image: Some(image),
      ..GltfPartFixture::default()
    };

    Ok(xrf_fs::write(
      models.join(format!("{name}.glb")),
      part.write(GltfFormat::Binary, name)?.bytes,
    )?)
  };

  xrf_fs::create_dir_all(&models)?;
  write("inside", GltfImageFixture::Inside(picture.clone()))?;
  write("broken", GltfImageFixture::Inside(b"no picture".to_vec()))?;
  xrf_fs::write(models.join("beside.png"), picture)?;

  let host: XrayVfsHost = XrayVfsHost::default();
  let resolver: TextureResolver = TextureResolver::new(
    XrayRoots::one(root, XrayMountMode::Directory),
    XrayTextureScope::shared(),
    [],
  );

  for (name, reference) in [
    ("inside", "models\\inside.glb#image0"),
    ("beside", "models\\beside.png#image"),
  ] {
    let texture: DdsFile = DdsFile::read_from_vec(resolver.read(&host, reference)?.expect("the picture is found"))?;

    assert_eq!(texture.metadata().mipmap_levels, 3, "{name}");
    assert_eq!(
      texture.decode_rgba(0)?,
      RgbaImage::from_pixel(6, 3, Rgba([200, 100, 50, 30])),
      "{name}"
    );
    assert!(resolver.get_stamp(&host, reference).is_some(), "{name}");
  }

  // The stamp is that of the file that holds the picture, so one painted over is read again.
  let stamp: Option<u64> = resolver.get_stamp(&host, "models\\beside.png#image");

  xrf_fs::write(models.join("beside.png"), b"painted over")?;
  assert_ne!(resolver.get_stamp(&host, "models\\beside.png#image"), stamp);

  assert!(resolver.read(&host, "models\\broken.glb#image0").is_err());
  assert!(resolver.read(&host, "models\\inside.glb#image1").is_err());
  assert_eq!(resolver.read(&host, "models\\absent.glb#image0")?, None);

  Ok(())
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
