use std::path::PathBuf;
use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_image::RgbaImage;
use xrf_item::ItemCells;
use xrf_job::ExecutionRequest;
use xrf_renderer_contract::RenderViewportId;
use xrf_renderer_host::RendererLibraries;
use xrf_renderer_offscreen::OffscreenRenderer;
use xrf_streaming::LoadWorkers;
use xrf_testing::{GeneratedResources, GpuRequirement};
use xrf_vfs::{XrayMountMode, XrayRoots, XrayVfsHost};

use crate::renderer::IconRenderer;
use crate::scene::{IconModel, ModelFiles, SceneModel};
use crate::settings::{IconPreset, IconQuality, IconSettings, IconView};
use crate::tests::fixtures::board;

// The renderer has drawn nothing when the first icon is requested, and each later one is requested before its model is
// shown.
#[test]
fn draws_models_one_after_another_with_no_window() {
  let directory: PathBuf = GeneratedResources::create_dir("icon-renderer/empty-tree").expect("the directory is made");
  let roots: XrayRoots = XrayRoots::from_paths([directory], XrayMountMode::ContainingInstallation);
  let files: ModelFiles = ModelFiles::open(Arc::new(XrayVfsHost::default()), roots).expect("the directory opens");
  let renderer: OffscreenRenderer = OffscreenRenderer::new(
    LoadWorkers::new(Arc::new(
      ExecutionRequest::Auto.resolve().build_pool().expect("the pool starts"),
    )),
    Arc::new(RendererLibraries::new(None)),
  );
  let mut icons: IconRenderer = IconRenderer::attach(
    renderer.get_queue().clone(),
    Arc::clone(renderer.get_world()),
    RenderViewportId(1),
  );
  let settings: IconSettings = IconSettings {
    view: IconView {
      yaw: 0.0,
      pitch: 0.0,
      ..IconView::default()
    },
    look: IconPreset::Neutral.get_look(),
    quality: IconQuality::of_density(50),
  };
  let mut draw = |size: f32| -> XrfResult<RgbaImage> {
    let scene: SceneModel = SceneModel::of_file("board", &board(size), files.get_search(), files.get_roots());

    icons.render(
      &IconModel::new(Arc::new(scene), Arc::clone(files.get_vfs()), |_| false)?,
      &settings,
      ItemCells { columns: 2, rows: 1 },
    )
  };
  let first: RgbaImage = match draw(1.0) {
    Ok(icon) => icon,
    Err(error) => return GpuRequirement::skip_without_device(format_args!("no icon drawn: {error}")),
  };

  assert_eq!(first.dimensions(), (100, 50));
  assert_eq!(first.get_pixel(50, 25)[3], 255, "the board stands in the middle");
  assert_eq!(first.get_pixel(2, 25)[3], 0, "and nothing beside it");

  // Framing follows the size, so the same board twice as large gives the same picture.
  let second: RgbaImage = draw(2.0).expect("a second model");

  assert_eq!(second.dimensions(), first.dimensions());
  assert_eq!(second.get_pixel(50, 25)[3], 255);
  assert_eq!(draw(1.0).expect("the first again"), first);
}
