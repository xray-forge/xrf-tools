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
  assert_eq!(DeveloperPanelKind::ALL, [DeveloperPanelKind::Graphics]);
  assert_eq!(DeveloperPanelKind::Graphics.get_name(), "graphics");
  assert_eq!(DeveloperPanelKind::Graphics.get_title(), "Graphics");
  assert_eq!(
    DeveloperPanelKind::of_name("Graphics"),
    Some(DeveloperPanelKind::Graphics)
  );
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
