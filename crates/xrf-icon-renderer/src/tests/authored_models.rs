//! Icons of models in glTF files, which stand for the visuals of X-Ray.

use std::path::PathBuf;
use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_gltf::GltfFormat;
use xrf_image::RgbaImage;
use xrf_item::ItemCells;
use xrf_math::Vector3d;
use xrf_model_gltf_import::fixtures::{GltfImageFixture, GltfPartFixture, GltfRiggedFixture};
use xrf_testing::GeneratedResources;
use xrf_vfs::{XrayLogicalPath, XrayMountMode, XrayRoots, XrayVfsHost};
use xrf_world::WorldSceneSource;

use crate::picture::{IconFingerprint, IconPicture};
use crate::scene::{IconModel, ModelFiles, ModelScene, SceneModel};
use crate::settings::{IconQuality, IconRenderConfig, IconSettings, IconView, ModelShape};

fn write(name: &str, bytes: &[u8]) -> XrfResult<PathBuf> {
  let root: PathBuf = GeneratedResources::create_dir(&format!("authored-icons/{name}"))?;

  xrf_fs::create_dir_all(root.join("models/props"))?;
  xrf_fs::write(root.join("models/props/plank.glb"), bytes)?;

  Ok(root)
}

fn open(root: PathBuf) -> XrfResult<ModelFiles> {
  ModelFiles::open(
    Arc::new(XrayVfsHost::default()),
    XrayRoots::from_paths([root], XrayMountMode::Directory),
  )
}

fn visual() -> XrayLogicalPath {
  XrayLogicalPath::new("meshes\\props\\plank.ogf").expect("a path")
}

#[test]
fn takes_the_model_and_its_shape_from_a_gltf_file_of_the_name() -> XrfResult {
  let content = GltfPartFixture::default().write(GltfFormat::Binary, "plank")?;
  let files: ModelFiles = open(write("shape", &content.bytes)?)?;

  assert_eq!(
    SceneModel::read(&visual(), &files)?.package.description.submeshes.len(),
    1
  );
  assert_eq!(ModelShape::find(&visual(), &files).size, Vector3d::new(2.0, 1.0, 0.0));

  let absent: XrayLogicalPath = XrayLogicalPath::new("meshes\\props\\barrel.ogf")?;

  assert!(SceneModel::read(&absent, &files).is_err());
  assert_eq!(ModelShape::find(&absent, &files), ModelShape::default());

  Ok(())
}

#[test]
fn hides_the_parts_of_a_model_by_its_bones() -> XrfResult {
  let content = GltfRiggedFixture::default().write(GltfFormat::Binary, "plank")?;
  let files: ModelFiles = open(write("bones", &content.bytes)?)?;
  let scene: Arc<SceneModel> = Arc::new(SceneModel::read(&visual(), &files)?);

  assert_eq!(scene.list_hidden_bones(|bone| bone == "lid"), [1]);
  // The renderer hides a bone once it has the skeleton.
  assert_eq!(
    ModelScene::new(scene, Arc::clone(files.get_vfs()), 0.0)
      .read_animations("plank")?
      .count_bones(),
    2
  );

  Ok(())
}

#[test]
fn names_an_icon_by_the_picture_that_its_model_brings() -> XrfResult {
  let settings: IconSettings = IconRenderConfig::from(IconView::WEAPON).to_settings(IconQuality::of_density(50));
  let name = |color: [u8; 4]| -> XrfResult<[u8; 16]> {
    let part: GltfPartFixture = GltfPartFixture {
      image: Some(GltfImageFixture::Named("plank.png")),
      ..GltfPartFixture::default()
    };
    let root: PathBuf = write("picture", &part.write(GltfFormat::Binary, "plank")?.bytes)?;

    let picture: PathBuf = root.join("models/props/plank.png");

    xrf_fs::write(
      &picture,
      IconPicture::encode(&RgbaImage::from_pixel(4, 4, color.into()), &picture)?,
    )?;

    let files: ModelFiles = open(root)?;
    let scene: SceneModel = SceneModel::read(&visual(), &files)?;
    let model: IconModel = IconModel::new(Arc::new(scene), Arc::clone(files.get_vfs()), |_| false)?;

    IconFingerprint::of(&model, &settings, ItemCells { columns: 2, rows: 1 }, [0; 16])
  };
  let brown: [u8; 4] = [120, 80, 40, 255];

  assert_eq!(name(brown)?, name(brown)?);
  assert_ne!(name(brown)?, name([80, 120, 40, 255])?);

  Ok(())
}
