//! The player's HUD as painted: its crosshair at the view's centre, its condition bottom left and its quick slots
//! bottom centre.

use egui::epaint::Vertex;

use crate::hud::ui_crosshair::UiCrosshair;
use crate::hud::ui_hud::UiHud;
use crate::hud::ui_hud_bar::UiHudBar;
use crate::tests::fixtures::{VIEW, find, paint};

#[test]
fn paints_the_crosshair_around_the_views_centre_out_to_its_arms() {
  let hud: UiHud = UiHud {
    crosshair: Some(UiCrosshair {
      radius: 0.01,
      length: 0.02,
      color: [255, 0, 0, 255],
    }),
    readout: vec![String::from("27/90 A")],
    ..UiHud::default()
  };
  let vertices: Vec<Vertex> = paint(&hud);
  let red: Vec<egui::Pos2> = find(&vertices, |color| color.r() > 0 && color.g() == 0 && color.b() == 0);
  let center: egui::Pos2 = (VIEW / 2.0).to_pos2();
  let reach: f32 = red
    .iter()
    .map(|point| (point.x - center.x).abs().max((point.y - center.y).abs()))
    .fold(0.0, f32::max);

  assert!(!red.is_empty(), "the crosshair is painted");
  // Arms end 3% of the width from the centre, 38.4 points, and a pixel's feathering past it.
  assert!((38.0..40.0).contains(&reach), "{reach}");
}

#[test]
fn paints_the_condition_bars_bottom_left_filled_by_their_share() {
  let hud: UiHud = UiHud {
    bars: vec![UiHudBar {
      name: String::from("health"),
      share: 0.5,
      color: [0, 0, 255, 255],
      mark: Some(String::from("bleeding")),
    }],
    effects: vec![String::from("bread:boost_health_restore 5 s")],
    ..UiHud::default()
  };
  let vertices: Vec<Vertex> = paint(&hud);
  let blue: Vec<egui::Pos2> = find(&vertices, |color| color.r() == 0 && color.g() == 0 && color.b() > 0);
  let right: f32 = blue.iter().map(|point| point.x).fold(0.0, f32::max);

  assert!(!blue.is_empty(), "the bar is painted");
  assert!(blue.iter().all(|point| point.x < 640.0 && point.y > 600.0), "{blue:?}");
  // Half of the 160-point bar from 8 points in, and a pixel's feathering past it.
  assert!((87.0..90.0).contains(&right), "{right}");
}

#[test]
fn paints_the_quick_slot_cells_in_a_row_bottom_centre() {
  let hud: UiHud = UiHud {
    quick: vec![String::from("1 medkit x2"), String::from("2 bread x0")],
    ..UiHud::default()
  };
  let vertices: Vec<Vertex> = paint(&hud);
  let cells: Vec<egui::Pos2> = find(&vertices, |color| {
    color.r() == 0 && color.g() == 0 && color.b() == 0 && color.a() > 0
  });

  assert!(!cells.is_empty(), "the cells are painted");
  assert!(
    cells
      .iter()
      .all(|point| (VIEW.x * 0.25..VIEW.x * 0.75).contains(&point.x) && point.y > VIEW.y * 0.8),
    "{cells:?}"
  );
}
