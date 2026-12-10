//! The player's HUD painted by the developer layer: its crosshair at the view's centre, never over a load.

use xrf_renderer_contract::RenderUiOverlayVertex;

use crate::hud::developer_crosshair::DeveloperCrosshair;
use crate::hud::developer_hud::DeveloperHud;
use crate::layer::developer_build::DeveloperBuild;
use crate::layer::developer_layer::DeveloperLayer;
use crate::layer::developer_loading::DeveloperLoading;
use crate::layer::developer_view::DeveloperView;

const VIEW: DeveloperView = DeveloperView {
  width: 1280,
  height: 720,
  scale: 1.0,
  pixel_density: 1.0,
};

fn hud() -> DeveloperHud {
  DeveloperHud {
    crosshair: Some(DeveloperCrosshair {
      radius: 0.01,
      length: 0.02,
      color: [255, 0, 0, 255],
    }),
    readout: vec![String::from("27/90 A")],
  }
}

/// The vertices in the crosshair's pure red, which nothing else of the layer paints.
fn find_red(build: DeveloperBuild<'_>) -> Vec<[f32; 2]> {
  DeveloperLayer::default()
    .build(build)
    .ui_overlay
    .meshes
    .into_iter()
    .flat_map(|mesh| mesh.vertices)
    .filter(|vertex: &RenderUiOverlayVertex| {
      let [red, green, blue, _] = vertex.color;

      red > 0 && green == 0 && blue == 0
    })
    .map(|vertex| vertex.position)
    .collect()
}

#[test]
fn paints_the_crosshair_around_the_views_centre_out_to_its_arms() {
  let hud: DeveloperHud = hud();
  let red: Vec<[f32; 2]> = find_red(DeveloperBuild {
    hud: Some(&hud),
    ..DeveloperBuild::over(VIEW)
  });
  let reach: f32 = red
    .iter()
    .map(|[x, y]| (x - 640.0).abs().max((y - 360.0).abs()))
    .fold(0.0, f32::max);

  assert!(!red.is_empty(), "the crosshair is painted");
  // Arms end 3% of the width from the centre, 38.4 points, and a pixel's feathering past it.
  assert!((38.0..40.0).contains(&reach), "{reach}");
}

#[test]
fn paints_no_hud_over_a_load() {
  let hud: DeveloperHud = hud();
  let loading: DeveloperLoading = DeveloperLoading {
    title: String::from("Zaton"),
    detail: String::new(),
    progress: 0.5,
  };

  assert!(
    find_red(DeveloperBuild {
      hud: Some(&hud),
      loading: Some(&loading),
      ..DeveloperBuild::over(VIEW)
    })
    .is_empty()
  );
  assert!(find_red(DeveloperBuild::over(VIEW)).is_empty());
}
