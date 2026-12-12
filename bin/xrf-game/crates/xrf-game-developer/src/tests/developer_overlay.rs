//! A lent overlay painted by the developer layer under everything, given the room the camera readout takes, never over a
//! load.

use std::cell::Cell;

use xrf_renderer_contract::RenderUiOverlayVertex;

use crate::layer::developer_build::DeveloperBuild;
use crate::layer::developer_layer::DeveloperLayer;
use crate::layer::developer_loading::DeveloperLoading;
use crate::layer::developer_view::DeveloperView;
use crate::overlay::developer_overlay::DeveloperOverlay;
use crate::overlay::developer_overlay_room::DeveloperOverlayRoom;

const VIEW: DeveloperView = DeveloperView {
  width: 1280,
  height: 720,
  scale: 1.0,
  pixel_density: 1.0,
};

/// Paints a pure red square at the centre, which nothing else of the layer paints, and keeps the room it was given.
#[derive(Default)]
struct RedSquare {
  room: Cell<Option<DeveloperOverlayRoom>>,
}

impl DeveloperOverlay for RedSquare {
  fn show(&self, ui: &egui::Ui, room: DeveloperOverlayRoom) {
    let center: egui::Pos2 = ui.ctx().content_rect().center();

    ui.painter().rect_filled(
      egui::Rect::from_center_size(center, egui::vec2(10.0, 10.0)),
      0.0,
      egui::Color32::RED,
    );
    self.room.set(Some(room));
  }
}

/// How many vertices of the build are in pure red.
fn count_red(build: DeveloperBuild<'_>) -> usize {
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
    .count()
}

#[test]
fn paints_the_overlay_with_the_room_the_camera_readout_takes() {
  let overlay: RedSquare = RedSquare::default();
  let camera: [String; 1] = [String::from("x 1.0 y 2.0 z 3.0")];

  assert!(
    count_red(DeveloperBuild {
      camera: &camera,
      overlay: Some(&overlay),
      ..DeveloperBuild::over(VIEW)
    }) > 0
  );

  let room: egui::Rect = overlay
    .room
    .get()
    .and_then(|room| room.camera)
    .expect("the readout's room");

  assert!(
    room.right() <= 1280.0 && room.bottom() <= 720.0 && room.left() > 640.0,
    "{room:?}"
  );
}

#[test]
fn paints_no_overlay_over_a_load() {
  let overlay: RedSquare = RedSquare::default();
  let loading: DeveloperLoading = DeveloperLoading {
    title: String::from("Zaton"),
    detail: String::new(),
    progress: 0.5,
  };

  assert_eq!(
    count_red(DeveloperBuild {
      overlay: Some(&overlay),
      loading: Some(&loading),
      ..DeveloperBuild::over(VIEW)
    }),
    0
  );
  assert_eq!(overlay.room.get(), None, "never asked to paint");
}
