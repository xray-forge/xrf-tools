use std::sync::Arc;

use xrf_renderer::{RenderFramePhases, RenderFrameReport};

use crate::layer::developer_build::DeveloperBuild;
use crate::layer::developer_layer::DeveloperLayer;
use crate::layer::developer_view::DeveloperView;
use crate::panel::alife::developer_alife_panel::DeveloperAlifePanel;
use crate::panel::developer_panel::DeveloperPanel;
use crate::panel::developer_panel_kind::DeveloperPanelKind;
use crate::panel::developer_panels::DeveloperPanels;
use crate::panel::graphics::developer_frame_strip::DeveloperFrameStrip;
use crate::panel::graphics::developer_graphics_panel::DeveloperGraphicsPanel;
use crate::panel::inspector::developer_inspector_panel::DeveloperInspectorPanel;
use crate::panel::weather::developer_weather_panel::DeveloperWeatherPanel;

const VIEW: DeveloperView = DeveloperView {
  width: 1280,
  height: 720,
  scale: 1.0,
  pixel_density: 1.0,
};

#[test]
fn names_each_panel_as_the_console_opens_it() {
  assert_eq!(
    DeveloperPanelKind::ALL,
    [
      DeveloperPanelKind::Graphics,
      DeveloperPanelKind::Alife,
      DeveloperPanelKind::Weather,
      DeveloperPanelKind::Inspector
    ]
  );
  assert_eq!(DeveloperPanelKind::Graphics.get_name(), "graphics");
  assert_eq!(DeveloperPanelKind::Graphics.get_title(), "Graphics");
  assert_eq!(DeveloperPanelKind::Alife.get_name(), "alife");
  assert_eq!(DeveloperPanelKind::Alife.get_title(), "A-Life");
  assert_eq!(DeveloperPanelKind::Weather.get_name(), "weather");
  assert_eq!(DeveloperPanelKind::Weather.get_title(), "Weather and time");
  assert_eq!(DeveloperPanelKind::Inspector.get_name(), "inspector");
  assert_eq!(DeveloperPanelKind::Inspector.get_title(), "Inspector");
  assert_eq!(
    DeveloperPanelKind::of_name("Graphics"),
    Some(DeveloperPanelKind::Graphics)
  );
  assert_eq!(DeveloperPanelKind::of_name("ALIFE"), Some(DeveloperPanelKind::Alife));
  assert_eq!(DeveloperPanelKind::of_name("frame"), None);
  assert_eq!(DeveloperPanelKind::of_name("audio"), None);
}

/// The vertices of the triangles `layer` builds over the view with `graphics` lent open, or no panel, as many as it
/// draws; built twice, as egui lays a new window out unseen in its first frame.
fn count_vertices(layer: &mut DeveloperLayer, mut graphics: Option<&mut DeveloperGraphicsPanel>) -> usize {
  let mut count: usize = 0;

  for _ in 0..2 {
    let panels: Vec<&mut dyn DeveloperPanel> = graphics
      .as_deref_mut()
      .map(|panel| panel as &mut dyn DeveloperPanel)
      .into_iter()
      .collect();

    count = layer
      .build(DeveloperBuild {
        panels,
        ..DeveloperBuild::over(VIEW)
      })
      .layer
      .meshes
      .iter()
      .map(|mesh| mesh.vertices.len())
      .sum();
  }

  count
}

#[test]
fn draws_a_lent_panel_and_what_its_open_sections_show_and_nothing_once_no_longer_lent() {
  let mut layer: DeveloperLayer = DeveloperLayer::default();
  let mut graphics: DeveloperGraphicsPanel = DeveloperGraphicsPanel::default();
  let shut: usize = count_vertices(&mut layer, None);
  let empty: usize = count_vertices(&mut layer, Some(&mut graphics));

  graphics.get_graphics_mut().set_strip(DeveloperFrameStrip {
    times: vec![16.0, 17.0, 40.0, 16.5],
    median: 16.75,
    p99: 40.0,
    summary: String::from("4 frames over 0.1 s"),
  });

  let stripped: usize = count_vertices(&mut layer, Some(&mut graphics));

  graphics.get_graphics_mut().set_report(Some(Arc::new(RenderFrameReport {
    phases: RenderFramePhases {
      update: 0.4,
      record: 2.1,
      present: 0.2,
      ..RenderFramePhases::default()
    },
    cpu_time: 4.2,
    ..RenderFrameReport::default()
  })));

  let reported: usize = count_vertices(&mut layer, Some(&mut graphics));

  // Its headers alone are still a window; the strip's bars and lines add to it, and the phases' rows in place of the
  // line saying none came; no longer lent, it is gone.
  assert!(empty > shut, "{empty} over {shut}");
  assert!(stripped > empty, "{stripped} over {empty}");
  assert!(reported > stripped, "{reported} over {stripped}");
  assert_eq!(count_vertices(&mut layer, None), shut);
  assert!(
    layer.get_panels_mut().take_closed().is_empty(),
    "nothing shut but by a close button"
  );
}

/// The room panels are drawn in, as below a drawer.
const FREE: egui::Rect = egui::Rect::from_min_max(egui::pos2(0.0, 200.0), egui::pos2(1600.0, 900.0));

/// The panel views a test lends, one of each kind.
#[derive(Default)]
struct Views {
  graphics: DeveloperGraphicsPanel,
  alife: DeveloperAlifePanel,
  weather: DeveloperWeatherPanel,
  inspector: DeveloperInspectorPanel,
}

impl Views {
  /// The views of `kinds`, lent in that order.
  fn lend(&mut self, kinds: &[DeveloperPanelKind]) -> Vec<&mut dyn DeveloperPanel> {
    let mut graphics: Option<&mut dyn DeveloperPanel> = Some(&mut self.graphics);
    let mut alife: Option<&mut dyn DeveloperPanel> = Some(&mut self.alife);
    let mut weather: Option<&mut dyn DeveloperPanel> = Some(&mut self.weather);
    let mut inspector: Option<&mut dyn DeveloperPanel> = Some(&mut self.inspector);

    kinds
      .iter()
      .filter_map(|kind| match kind {
        DeveloperPanelKind::Graphics => graphics.take(),
        DeveloperPanelKind::Alife => alife.take(),
        DeveloperPanelKind::Weather => weather.take(),
        DeveloperPanelKind::Inspector => inspector.take(),
      })
      .collect()
  }
}

/// Draws the views of `kinds` into `context` for a few frames, as egui lays a new window out over its first ones,
/// answering where each window stands, in the kinds' own order.
fn place(context: &egui::Context, views: &mut Views, kinds: &[DeveloperPanelKind]) -> Vec<egui::Rect> {
  let mut panels: DeveloperPanels = DeveloperPanels::default();

  for _ in 0..3 {
    let mut lent: Vec<&mut dyn DeveloperPanel> = views.lend(kinds);
    let mut output: egui::FullOutput =
      context.run_ui(egui::RawInput::default(), |ui| panels.show(ui.ctx(), FREE, &mut lent));

    output.textures_delta.clear();
  }

  DeveloperPanelKind::ALL
    .into_iter()
    .filter(|kind| kinds.contains(kind))
    .filter_map(|kind| context.memory(|memory| memory.area_rect(DeveloperPanels::get_window_id(kind))))
    .collect()
}

/// Asserts `first`, at the room's right edge, and `next`, left of it the margin between, cover each other nowhere.
fn assert_side_by_side(first: egui::Rect, next: egui::Rect) {
  assert!(
    (first.right() - (FREE.right() - 8.0)).abs() < 1.0,
    "{first:?} at the right edge"
  );
  assert!(next.right() <= first.left() - 7.0, "{next:?} left of {first:?}");
  assert!(
    (next.top() - first.top()).abs() < 1.0,
    "the same top: {next:?}, {first:?}"
  );
  assert!(!next.intersects(first));
}

#[test]
fn opens_each_next_panel_left_of_those_open_before_it_whichever_opens_first() {
  use DeveloperPanelKind::{Alife, Graphics};

  // A-Life first, the graphics panel later: the graphics panel opens left of it.
  let context: egui::Context = egui::Context::default();
  let mut views: Views = Views::default();

  place(&context, &mut views, &[Alife]);

  let rects: Vec<egui::Rect> = place(&context, &mut views, &[Graphics, Alife]);

  assert_side_by_side(rects[1], rects[0]);

  // The graphics panel first, A-Life later.
  let context: egui::Context = egui::Context::default();
  let mut views: Views = Views::default();

  place(&context, &mut views, &[Graphics]);

  let rects: Vec<egui::Rect> = place(&context, &mut views, &[Graphics, Alife]);

  assert_side_by_side(rects[0], rects[1]);

  // Both in one build, whatever order they are lent in: the first kind at the edge, the next left of it.
  let context: egui::Context = egui::Context::default();
  let mut views: Views = Views::default();
  let rects: Vec<egui::Rect> = place(&context, &mut views, &[Alife, Graphics]);

  assert_side_by_side(rects[0], rects[1]);
}
