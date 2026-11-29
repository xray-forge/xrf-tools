use std::sync::Arc;

use xrf_renderer::{RenderFramePhases, RenderFrameReport};

use crate::layer::developer_build::DeveloperBuild;
use crate::layer::developer_layer::DeveloperLayer;
use crate::layer::developer_view::DeveloperView;
use crate::panel::developer_panel::DeveloperPanel;
use crate::panel::developer_panel_kind::DeveloperPanelKind;
use crate::panel::developer_panels::DeveloperPanels;
use crate::panel::graphics::developer_frame_strip::DeveloperFrameStrip;
use crate::panel::graphics::developer_graphics_panel::DeveloperGraphicsPanel;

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
      DeveloperPanelKind::Inspector,
      DeveloperPanelKind::Audio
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
  assert_eq!(DeveloperPanelKind::Audio.get_name(), "audio");
  assert_eq!(DeveloperPanelKind::Audio.get_title(), "Audio");
  assert_eq!(
    DeveloperPanelKind::of_name("Graphics"),
    Some(DeveloperPanelKind::Graphics)
  );
  assert_eq!(DeveloperPanelKind::of_name("ALIFE"), Some(DeveloperPanelKind::Alife));
  assert_eq!(DeveloperPanelKind::of_name("frame"), None);
  assert_eq!(DeveloperPanelKind::of_name("Audio"), Some(DeveloperPanelKind::Audio));
  assert_eq!(DeveloperPanelKind::of_name("sound"), None);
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

/// A panel of a kind that is only as wide and as tall as it is told, so a test sizes it at will.
struct SizedPanel {
  kind: DeveloperPanelKind,
  width: f32,
  height: f32,
}

impl DeveloperPanel for SizedPanel {
  fn get_kind(&self) -> DeveloperPanelKind {
    self.kind
  }

  fn show(&mut self, ui: &mut egui::Ui) {
    ui.set_min_width(self.width);
    ui.set_min_height(self.height);
    ui.label(self.kind.get_title());
  }
}

/// A panel of each kind, 300 points wide, and the layer's panel windows over a context of their own.
struct Room {
  context: egui::Context,
  windows: DeveloperPanels,
  views: Vec<SizedPanel>,
  free: egui::Rect,
}

impl Room {
  fn new(free: egui::Rect) -> Self {
    Self {
      context: egui::Context::default(),
      windows: DeveloperPanels::default(),
      views: DeveloperPanelKind::ALL
        .into_iter()
        .map(|kind| SizedPanel {
          kind,
          width: 300.0,
          height: 0.0,
        })
        .collect(),
      free,
    }
  }

  fn get_view_mut(&mut self, kind: DeveloperPanelKind) -> &mut SizedPanel {
    self
      .views
      .iter_mut()
      .find(|view| view.kind == kind)
      .expect("a view of each kind")
  }

  /// Builds one frame with `open` lent and `events` given.
  fn build(&mut self, open: &[DeveloperPanelKind], events: Vec<egui::Event>) {
    let Self {
      context,
      windows,
      views,
      free,
    } = self;
    let mut lent: Vec<&mut dyn DeveloperPanel> = views
      .iter_mut()
      .filter(|view| open.contains(&view.kind))
      .map(|view| view as &mut dyn DeveloperPanel)
      .collect();
    let input: egui::RawInput = egui::RawInput {
      screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(2000.0, 1000.0))),
      events,
      ..egui::RawInput::default()
    };
    let mut output: egui::FullOutput = context.run_ui(input, |ui| windows.show(ui.ctx(), *free, &mut lent));

    output.textures_delta.clear();
  }

  /// Builds a few frames with `open` lent, as egui lays a new window out over its first ones and a widened one moves
  /// its neighbours a frame later, answering where each window of `open` stands, in that order.
  fn place(&mut self, open: &[DeveloperPanelKind]) -> Vec<egui::Rect> {
    for _ in 0..4 {
      self.build(open, Vec::new());
    }

    open.iter().map(|kind| self.find_rect(*kind)).collect()
  }

  fn find_rect(&self, kind: DeveloperPanelKind) -> egui::Rect {
    self
      .context
      .memory(|memory| memory.area_rect(self.windows.get_window_id(kind)))
      .expect("the window was laid out")
  }

  /// Drags `kind`'s window by its title `by` points, a frame a step, `open` lent throughout.
  fn drag(&mut self, open: &[DeveloperPanelKind], kind: DeveloperPanelKind, by: egui::Vec2) {
    let title: egui::Pos2 = self.find_rect(kind).left_top() + egui::vec2(40.0, 10.0);
    let button = |pos: egui::Pos2, pressed: bool| egui::Event::PointerButton {
      pos,
      button: egui::PointerButton::Primary,
      pressed,
      modifiers: egui::Modifiers::NONE,
    };

    self.build(open, vec![egui::Event::PointerMoved(title), button(title, true)]);
    self.build(open, vec![egui::Event::PointerMoved(title + by * 0.5)]);
    self.build(open, vec![egui::Event::PointerMoved(title + by)]);
    self.build(open, vec![button(title + by, false)]);
  }
}

/// Asserts `rects`, in the row's order, stand from the room's right edge leftwards, the margin between each, at one
/// top, inside the room, top to bottom too, none covering another.
fn assert_row(free: egui::Rect, rects: &[egui::Rect]) {
  assert!(
    (rects[0].right() - (free.right() - 8.0)).abs() < 1.0,
    "{:?} at the right edge",
    rects[0]
  );

  for pair in rects.windows(2) {
    assert!(
      pair[1].right() <= pair[0].left() - 7.0,
      "{:?} left of {:?}",
      pair[1],
      pair[0]
    );
    assert!((pair[1].top() - pair[0].top()).abs() < 1.0, "one top: {pair:?}");
  }

  for (index, rect) in rects.iter().enumerate() {
    assert!(rect.left() >= free.left() - 0.5, "{rect:?} inside {free:?}");
    assert!(
      rect.top() >= free.top() - 0.5 && rect.bottom() <= free.bottom() + 0.5,
      "{rect:?} inside {free:?} top to bottom"
    );
    assert!(
      rects[index + 1..].iter().all(|other| !other.intersects(*rect)),
      "{rect:?} covers another of {rects:?}"
    );
  }
}

#[test]
fn lays_one_to_four_panels_in_a_row_from_the_right_edge_covering_none() {
  for count in 1..=DeveloperPanelKind::ALL.len() {
    let mut room: Room = Room::new(FREE);
    let open: &[DeveloperPanelKind] = &DeveloperPanelKind::ALL[..count];

    assert_row(FREE, &room.place(open));
  }
}

#[test]
fn holds_one_to_four_tall_panels_to_the_rooms_height_wide_or_narrow() {
  // The room between the readouts, in a wide window and a narrow one.
  let narrow: egui::Rect = egui::Rect::from_min_max(egui::pos2(0.0, 260.0), egui::pos2(900.0, 820.0));

  for free in [FREE, narrow] {
    for count in 1..=DeveloperPanelKind::ALL.len() {
      let mut room: Room = Room::new(free);
      let open: &[DeveloperPanelKind] = &DeveloperPanelKind::ALL[..count];

      for view in &mut room.views {
        view.width = 620.0;
        view.height = 2000.0;
      }

      let mut row: Vec<egui::Rect> = room.place(open);

      row.sort_by(|left, right| right.right().total_cmp(&left.right()));

      assert_row(free, &row);
      assert!(
        row.iter().all(|rect| rect.height() > free.height() - 40.0),
        "as tall as the room lets: {row:?} in {free:?}"
      );
    }
  }
}

#[test]
fn stands_panels_in_the_order_they_were_opened_the_first_rightmost() {
  use DeveloperPanelKind::{Alife, Graphics, Weather};

  let mut room: Room = Room::new(FREE);

  room.place(&[Weather]);
  room.place(&[Alife, Weather]);

  assert_row(FREE, &room.place(&[Weather, Alife, Graphics]));

  // Opened in one build, they join in their kinds' order.
  let mut room: Room = Room::new(FREE);

  assert_row(FREE, &room.place(&[Graphics, Alife, Weather]));
}

#[test]
fn pushes_the_panels_left_of_one_that_widens_further_left_covering_none() {
  use DeveloperPanelKind::{Alife, Graphics, Inspector};

  let mut room: Room = Room::new(FREE);
  let open: [DeveloperPanelKind; 3] = [Alife, Inspector, Graphics];

  room.place(&[Alife]);
  room.place(&[Alife, Inspector]);
  room.place(&open);
  room.get_view_mut(Alife).width = 520.0;

  let rects: Vec<egui::Rect> = room.place(&open);

  assert!(rects[0].width() > 500.0, "A-Life widened: {:?}", rects[0]);
  assert_row(FREE, &rects);
}

#[test]
fn keeps_a_panel_as_wide_as_it_has_been_until_it_is_shut() {
  use DeveloperPanelKind::{Alife, Graphics};

  let mut room: Room = Room::new(FREE);
  let open: [DeveloperPanelKind; 2] = [Graphics, Alife];

  room.get_view_mut(Graphics).width = 500.0;
  room.place(&[Graphics]);

  let wide: egui::Rect = room.place(&open)[0];

  room.get_view_mut(Graphics).width = 300.0;

  let narrowed: Vec<egui::Rect> = room.place(&open);

  assert!(
    (narrowed[0].width() - wide.width()).abs() < 1.0,
    "no narrower while open: {:?} from {wide:?}",
    narrowed[0]
  );
  assert_row(FREE, &narrowed);

  // Shut and opened again, it is as wide as its content now.
  room.place(&[Alife]);

  let reopened: Vec<egui::Rect> = room.place(&[Alife, Graphics]);

  assert!(
    reopened[1].width() < wide.width() - 150.0,
    "{:?} against {wide:?}",
    reopened[1]
  );
  assert_row(FREE, &reopened);
}

#[test]
fn rejoins_a_panel_shut_and_opened_again_at_the_rows_left_end_covering_none() {
  use DeveloperPanelKind::{Alife, Graphics, Weather};

  let mut room: Room = Room::new(FREE);

  room.place(&[Graphics]);
  room.place(&[Graphics, Alife]);
  room.place(&[Graphics, Alife, Weather]);

  // A-Life shut, the row closes up; opened again, it stands leftmost.
  assert_row(FREE, &room.place(&[Graphics, Weather]));
  assert_row(FREE, &room.place(&[Graphics, Weather, Alife]));
}

#[test]
fn floats_a_dragged_panel_where_it_was_left_until_shut_the_row_closing_up() {
  use DeveloperPanelKind::{Alife, Graphics};

  let mut room: Room = Room::new(FREE);
  let open: [DeveloperPanelKind; 2] = [Graphics, Alife];

  room.place(&[Graphics]);
  room.place(&open);

  let before: egui::Rect = room.find_rect(Graphics);

  room.drag(&open, Graphics, egui::vec2(-500.0, 100.0));

  let dropped: egui::Rect = room.find_rect(Graphics);
  let floating: egui::Rect = room.place(&open)[0];

  assert!(
    dropped.left() < before.left() - 400.0 && dropped.top() > before.top() + 50.0,
    "moved by the drag: {dropped:?} from {before:?}"
  );
  assert_eq!(floating, dropped, "left where it was dropped, not put back in the row");
  assert_row(FREE, &[room.find_rect(Alife)]);

  // Shut and opened again, it rejoins the row at its left end.
  room.place(&[Alife]);
  assert_row(FREE, &room.place(&[Alife, Graphics]));
}

#[test]
fn holds_the_widest_panels_to_a_share_of_a_narrow_room_covering_none() {
  use DeveloperPanelKind::Weather;

  // Room for four windows as narrow as their titles, not for three 620 points wide beside a narrow one.
  let narrow: egui::Rect = egui::Rect::from_min_max(egui::pos2(0.0, 200.0), egui::pos2(1500.0, 900.0));
  let mut room: Room = Room::new(narrow);

  for view in &mut room.views {
    view.width = 620.0;
  }

  room.get_view_mut(Weather).width = 100.0;

  let open: [DeveloperPanelKind; 4] = [
    DeveloperPanelKind::Graphics,
    DeveloperPanelKind::Alife,
    Weather,
    DeveloperPanelKind::Inspector,
  ];

  let rects: Vec<egui::Rect> = room.place(&open);
  let mut row: Vec<egui::Rect> = rects.clone();

  // In the row's order: the kinds', as they opened in one build.
  row.sort_by(|left, right| right.right().total_cmp(&left.right()));

  assert_row(narrow, &row);
  assert!(
    rects[2].width() < 350.0,
    "the narrow panel keeps the width its title asks: {:?}",
    rects[2]
  );
  assert!(
    rects[0].width() > rects[2].width() + 20.0,
    "the wide ones share what it leaves: {rects:?}"
  );
}
