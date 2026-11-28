use std::collections::BTreeSet;

use crate::layer::developer_layer::DeveloperLayer;
use crate::layer::developer_view::DeveloperView;
use crate::panel::developer_frame_strip::DeveloperFrameStrip;
use crate::panel::developer_panel::DeveloperPanel;
use crate::panel::developer_panel_kind::DeveloperPanelKind;
use crate::panel::developer_panels::DeveloperPanels;

const VIEW: DeveloperView = DeveloperView {
  width: 1280,
  height: 720,
  scale: 1.0,
  pixel_density: 1.0,
};

#[test]
fn names_each_panel_as_the_console_opens_it() {
  assert_eq!(DeveloperPanelKind::ALL, [DeveloperPanelKind::Frame]);
  assert_eq!(DeveloperPanelKind::Frame.get_name(), "frame");
  assert_eq!(DeveloperPanelKind::Frame.get_title(), "Frame times");
  assert_eq!(DeveloperPanelKind::of_name("Frame"), Some(DeveloperPanelKind::Frame));
  assert_eq!(DeveloperPanelKind::of_name("audio"), None);
}

#[test]
fn shows_only_the_panels_it_is_handed_as_open() {
  let mut panels: DeveloperPanels = DeveloperPanels::default();

  assert!(!panels.is_open(DeveloperPanelKind::Frame));

  panels.set_open(BTreeSet::from([DeveloperPanelKind::Frame]));

  assert!(panels.is_open(DeveloperPanelKind::Frame));
  assert_eq!(panels.get_frame_mut().get_kind(), DeveloperPanelKind::Frame);
  assert!(panels.take_closed().is_empty(), "nothing shut but by a close button");

  panels.set_open(BTreeSet::new());

  assert!(!panels.is_open(DeveloperPanelKind::Frame));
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

#[test]
fn draws_an_open_panel_and_its_strip_and_nothing_once_shut() {
  let mut layer: DeveloperLayer = DeveloperLayer::default();
  let shut: usize = count_vertices(&mut layer);

  layer
    .get_panels_mut()
    .set_open(BTreeSet::from([DeveloperPanelKind::Frame]));

  let empty: usize = count_vertices(&mut layer);

  layer.get_panels_mut().get_frame_mut().set_strip(DeveloperFrameStrip {
    times: vec![16.0, 17.0, 40.0, 16.5],
    median: 16.75,
    p99: 40.0,
    summary: String::from("4 frames over 0.1 s"),
  });

  let filled: usize = count_vertices(&mut layer);

  layer.get_panels_mut().set_open(BTreeSet::new());

  // An empty strip is still a window; its bars and lines add to it; shut, it is gone.
  assert!(empty > shut, "{empty} over {shut}");
  assert!(filled > empty, "{filled} over {empty}");
  assert_eq!(count_vertices(&mut layer), shut);
}
