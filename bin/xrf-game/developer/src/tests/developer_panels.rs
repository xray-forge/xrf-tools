use std::collections::BTreeSet;
use std::sync::Arc;

use xrf_renderer::{RenderFramePhases, RenderFrameReport};

use crate::layer::developer_layer::DeveloperLayer;
use crate::layer::developer_view::DeveloperView;
use crate::panel::developer_panel::DeveloperPanel;
use crate::panel::developer_panel_kind::DeveloperPanelKind;
use crate::panel::developer_panels::DeveloperPanels;
use crate::panel::graphics::developer_frame_strip::DeveloperFrameStrip;
use crate::panel::graphics::developer_graphics::DeveloperGraphics;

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
    [DeveloperPanelKind::Graphics, DeveloperPanelKind::Alife]
  );
  assert_eq!(DeveloperPanelKind::Graphics.get_name(), "graphics");
  assert_eq!(DeveloperPanelKind::Graphics.get_title(), "Graphics");
  assert_eq!(DeveloperPanelKind::Alife.get_name(), "alife");
  assert_eq!(DeveloperPanelKind::Alife.get_title(), "A-Life");
  assert_eq!(
    DeveloperPanelKind::of_name("Graphics"),
    Some(DeveloperPanelKind::Graphics)
  );
  assert_eq!(DeveloperPanelKind::of_name("ALIFE"), Some(DeveloperPanelKind::Alife));
  assert_eq!(DeveloperPanelKind::of_name("frame"), None);
  assert_eq!(DeveloperPanelKind::of_name("audio"), None);
}

#[test]
fn shows_only_the_panels_it_is_handed_as_open() {
  let mut panels: DeveloperPanels = DeveloperPanels::default();

  assert!(!panels.is_open(DeveloperPanelKind::Graphics));

  panels.set_open(BTreeSet::from([DeveloperPanelKind::Graphics]));

  assert!(panels.is_open(DeveloperPanelKind::Graphics));
  assert_eq!(panels.get_graphics_mut().get_kind(), DeveloperPanelKind::Graphics);
  assert!(panels.take_closed().is_empty(), "nothing shut but by a close button");

  panels.set_open(BTreeSet::new());

  assert!(!panels.is_open(DeveloperPanelKind::Graphics));
}

/// The vertices of the triangles `layer` builds over the view, as many as it draws; built twice, as egui lays a new
/// window out unseen in its first frame.
fn count_vertices(layer: &mut DeveloperLayer) -> usize {
  layer.build(VIEW, &[], &[], None);
  layer
    .build(VIEW, &[], &[], None)
    .layer
    .meshes
    .iter()
    .map(|mesh| mesh.vertices.len())
    .sum()
}

fn get_graphics(layer: &mut DeveloperLayer) -> &mut DeveloperGraphics {
  layer.get_panels_mut().get_graphics_mut().get_graphics_mut()
}

#[test]
fn draws_an_open_panel_and_what_its_open_sections_show_and_nothing_once_shut() {
  let mut layer: DeveloperLayer = DeveloperLayer::default();
  let shut: usize = count_vertices(&mut layer);

  layer
    .get_panels_mut()
    .set_open(BTreeSet::from([DeveloperPanelKind::Graphics]));

  let empty: usize = count_vertices(&mut layer);

  get_graphics(&mut layer).set_strip(DeveloperFrameStrip {
    times: vec![16.0, 17.0, 40.0, 16.5],
    median: 16.75,
    p99: 40.0,
    summary: String::from("4 frames over 0.1 s"),
  });

  let stripped: usize = count_vertices(&mut layer);

  get_graphics(&mut layer).set_report(Some(Arc::new(RenderFrameReport {
    phases: RenderFramePhases {
      update: 0.4,
      record: 2.1,
      present: 0.2,
      ..RenderFramePhases::default()
    },
    cpu_time: 4.2,
    ..RenderFrameReport::default()
  })));

  let reported: usize = count_vertices(&mut layer);

  layer.get_panels_mut().set_open(BTreeSet::new());

  // Its headers alone are still a window; the strip's bars and lines add to it, and the phases' rows in place of the
  // line saying none came; shut, it is gone.
  assert!(empty > shut, "{empty} over {shut}");
  assert!(stripped > empty, "{stripped} over {empty}");
  assert!(reported > stripped, "{reported} over {stripped}");
  assert_eq!(count_vertices(&mut layer), shut);
}

/// The room panels are drawn in, as below a drawer.
const FREE: egui::Rect = egui::Rect::from_min_max(egui::pos2(0.0, 200.0), egui::pos2(1600.0, 900.0));

/// Draws `panels` into `context` for a few frames, as egui lays a new window out over its first ones, answering where
/// each open window stands.
fn place(context: &egui::Context, panels: &mut DeveloperPanels) -> Vec<egui::Rect> {
  for _ in 0..3 {
    let mut output: egui::FullOutput = context.run_ui(egui::RawInput::default(), |ui| panels.show(ui.ctx(), FREE));

    output.textures_delta.clear();
  }

  DeveloperPanelKind::ALL
    .into_iter()
    .filter(|kind| panels.is_open(*kind))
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
  let both: BTreeSet<DeveloperPanelKind> = BTreeSet::from(DeveloperPanelKind::ALL);

  // A-Life first, the graphics panel later: the graphics panel opens left of it.
  let context: egui::Context = egui::Context::default();
  let mut panels: DeveloperPanels = DeveloperPanels::default();

  panels.set_open(BTreeSet::from([DeveloperPanelKind::Alife]));
  place(&context, &mut panels);
  panels.set_open(both.clone());

  let rects: Vec<egui::Rect> = place(&context, &mut panels);

  assert_side_by_side(rects[1], rects[0]);

  // The graphics panel first, A-Life later.
  let context: egui::Context = egui::Context::default();
  let mut panels: DeveloperPanels = DeveloperPanels::default();

  panels.set_open(BTreeSet::from([DeveloperPanelKind::Graphics]));
  place(&context, &mut panels);
  panels.set_open(both.clone());

  let rects: Vec<egui::Rect> = place(&context, &mut panels);

  assert_side_by_side(rects[0], rects[1]);

  // Both in one build: the first in order at the edge, the next left of it.
  let context: egui::Context = egui::Context::default();
  let mut panels: DeveloperPanels = DeveloperPanels::default();

  panels.set_open(both);

  let rects: Vec<egui::Rect> = place(&context, &mut panels);

  assert_side_by_side(rects[0], rects[1]);
}
