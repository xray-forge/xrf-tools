use std::path::PathBuf;
use std::sync::Arc;

use xrf_item::ItemCells;
use xrf_renderer_contract::RenderTextureQuality;
use xrf_testing::GeneratedResources;
use xrf_vfs::{XrayMountMode, XrayRoots, XrayVfsHost};

use crate::picture::IconFingerprint;
use crate::scene::{IconModel, ModelFiles, SceneModel};
use crate::settings::{IconQuality, IconRenderConfig, IconSettings, IconView};
use crate::tests::fixtures::board;

#[test]
fn names_an_icon_by_all_it_is_drawn_from() {
  let directory: PathBuf = GeneratedResources::create_dir("icon-fingerprint").expect("the directory is made");
  let texture: PathBuf = directory.join("textures/test/board.dds");

  xrf_fs::create_dir_all(texture.parent().expect("a directory")).expect("the directory is made");
  xrf_fs::write(&texture, b"one picture").expect("the texture is written");

  // Each call opens the tree again, as another run would.
  let name = |size: f32, settings: &IconSettings, columns: u32, renderer: u8| -> [u8; 16] {
    let roots: XrayRoots = XrayRoots::from_paths([directory.clone()], XrayMountMode::ContainingInstallation);
    let files: ModelFiles = ModelFiles::open(Arc::new(XrayVfsHost::default()), roots).expect("the tree opens");
    let scene: SceneModel = SceneModel::of_file("board", &board(size), files.get_search(), files.get_roots());
    let model: IconModel =
      IconModel::new(Arc::new(scene), Arc::clone(files.get_vfs()), |_| false).expect("the board shows");

    IconFingerprint::of(&model, settings, ItemCells { columns, rows: 1 }, [renderer; 16]).expect("the icon is named")
  };
  let settings: IconSettings = IconRenderConfig::from(IconView::WEAPON).to_settings(IconQuality::of_density(50));
  let turned: IconSettings = IconSettings {
    view: IconView {
      yaw: settings.view.yaw + 1.0,
      ..settings.view
    },
    ..settings
  };
  let coarser: IconSettings = IconSettings {
    quality: IconQuality {
      texture_quality: RenderTextureQuality::Low,
      ..settings.quality
    },
    ..settings
  };
  let first: [u8; 16] = name(1.0, &settings, 2, 0);

  assert_eq!(name(1.0, &settings, 2, 0), first, "another run finds it");
  assert_ne!(name(2.0, &settings, 2, 0), first, "another model");
  assert_ne!(name(1.0, &turned, 2, 0), first, "another view");
  assert_ne!(name(1.0, &coarser, 2, 0), first, "coarser textures");
  assert_ne!(name(1.0, &settings, 3, 0), first, "other cells");
  assert_ne!(name(1.0, &settings, 2, 1), first, "another renderer");

  xrf_fs::write(&texture, b"two picture").expect("the texture is written");

  assert_ne!(
    name(1.0, &settings, 2, 0),
    first,
    "a texture changed in place, its size the same"
  );
}
