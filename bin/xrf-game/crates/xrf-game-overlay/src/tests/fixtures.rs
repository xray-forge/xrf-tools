use std::time::Duration;

use xrf_game_platform::{PlatformEvent, PlatformEventKind, PlatformScancode};
use xrf_renderer_contract::RenderUiOverlayVertex;

use crate::content::overlay_content::OverlayContent;
use crate::content::overlay_corners::OverlayCorners;
use crate::host::overlay_build::OverlayBuild;
use crate::host::overlay_host::OverlayHost;
use crate::input::overlay_view::OverlayView;

pub(crate) const VIEW: OverlayView = OverlayView {
  width: 1280,
  height: 720,
  scale: 1.0,
  pixel_density: 1.0,
};

pub(crate) fn press(scancode: PlatformScancode) -> PlatformEvent {
  create_key(scancode, true)
}

pub(crate) fn create_key(scancode: PlatformScancode, is_down: bool) -> PlatformEvent {
  PlatformEvent {
    at: Duration::ZERO,
    kind: PlatformEventKind::Key {
      scancode,
      is_down,
      is_repeat: false,
    },
  }
}

/// Content showing nothing, the host's own parts alone.
pub(crate) struct EmptyContent;

impl OverlayContent for EmptyContent {}

/// Content standing in for the tools and the screens: a block in each corner while `is_cornered`, and a pure red square
/// at the centre among the screens, keeping the corners it was given. Nothing else of a build paints pure red but a
/// failed toast, in egui's error colour.
#[derive(Default)]
pub(crate) struct TestContent {
  /// Whether the corners show a block.
  pub(crate) is_cornered: bool,
  /// The corners the screens were last given; `None` before they were shown.
  pub(crate) corners: Option<OverlayCorners>,
}

impl TestContent {
  /// Draws a block anchored to a corner by `anchor` with `offset`, returning its rect.
  fn show_block(ui: &egui::Ui, name: &str, anchor: egui::Align2, offset: egui::Vec2) -> egui::Rect {
    egui::Area::new(egui::Id::unique(name))
      .anchor(anchor, offset)
      .fade_in(false)
      .show(ui.ctx(), |ui| ui.label("60 fps · 16.6 ms"))
      .response
      .rect
  }
}

impl OverlayContent for TestContent {
  fn show_corners(&mut self, ui: &mut egui::Ui, free: egui::Rect) -> OverlayCorners {
    if !self.is_cornered {
      return OverlayCorners::default();
    }

    OverlayCorners {
      top_left: Some(Self::show_block(
        ui,
        "top_left",
        egui::Align2::LEFT_TOP,
        egui::vec2(8.0, free.top() + 8.0),
      )),
      bottom_right: Some(Self::show_block(
        ui,
        "bottom_right",
        egui::Align2::RIGHT_BOTTOM,
        egui::vec2(-8.0, -8.0),
      )),
    }
  }

  fn show_screens(&mut self, ui: &mut egui::Ui, corners: OverlayCorners) {
    ui.painter().rect_filled(
      egui::Rect::from_center_size(ui.ctx().content_rect().center(), egui::vec2(10.0, 10.0)),
      0.0,
      egui::Color32::RED,
    );
    self.corners = Some(corners);
  }
}

/// Builds `build` with `content` twice, as a new area paints nothing in its first build, returning the second's
/// vertices.
pub(crate) fn draw(
  host: &mut OverlayHost,
  build: OverlayBuild<'_>,
  content: &mut dyn OverlayContent,
) -> Vec<RenderUiOverlayVertex> {
  host.build(build, content);
  host
    .build(build, content)
    .ui_overlay
    .meshes
    .into_iter()
    .flat_map(|mesh| mesh.vertices)
    .collect()
}

/// How many of `vertices` are pure red.
pub(crate) fn count_red(vertices: &[RenderUiOverlayVertex]) -> usize {
  vertices
    .iter()
    .filter(|vertex| {
      let [red, green, blue, _] = vertex.color;

      red > 0 && green == 0 && blue == 0
    })
    .count()
}
