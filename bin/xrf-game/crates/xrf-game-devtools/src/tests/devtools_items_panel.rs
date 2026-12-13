use crate::panel::devtools_panel::DevtoolsPanel;
use crate::panel::items::devtools_item::DevtoolsItem;
use crate::panel::items::devtools_items::DevtoolsItems;
use crate::panel::items::devtools_items_panel::DevtoolsItemsPanel;
use crate::panel::items::devtools_items_request::DevtoolsItemsRequest;

const SCREEN: egui::Vec2 = egui::vec2(1600.0, 1200.0);

/// Panel over two categories, a rifle and bread in the first, a medkit in the second, drawn frame by frame.
struct Drawn {
  context: egui::Context,
  panel: DevtoolsItemsPanel,
  /// Texts the last frame painted, with positions.
  texts: Vec<(String, egui::Pos2)>,
}

impl Drawn {
  fn new() -> Self {
    let mut panel: DevtoolsItemsPanel = DevtoolsItemsPanel::default();
    let item = |section: &str, category: usize, name: &str, cells: [u32; 2]| DevtoolsItem {
      section: String::from(section),
      category,
      name: String::from(name),
      brief: String::from("1.00 kg, 10 RU"),
      details: Vec::new(),
      cells,
      picture: None,
    };
    let items: &mut DevtoolsItems = panel.get_items_mut();

    items.categories = vec![String::from("Rifles"), String::from("Medicine")];
    items.items = vec![
      item("wpn_ak74", 0, "AK-74", [5, 2]),
      item("bread", 0, "Bread", [1, 1]),
      item("medkit", 1, "Medkit", [1, 1]),
    ];

    let context: egui::Context = egui::Context::default();

    context.all_styles_mut(|style| style.animation_time = 0.0);

    let mut drawn: Self = Self {
      context,
      panel,
      texts: Vec::new(),
    };

    drawn.run(Vec::new());
    drawn
  }

  fn run(&mut self, events: Vec<egui::Event>) {
    let input: egui::RawInput = egui::RawInput {
      screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
      events,
      ..egui::RawInput::default()
    };
    let panel: &mut DevtoolsItemsPanel = &mut self.panel;
    let mut output: egui::FullOutput = self.context.run_ui(input, |ui| panel.show(ui));

    output.textures_delta.clear();
    self.texts = output
      .shapes
      .into_iter()
      .filter_map(|clipped| match clipped.shape {
        egui::Shape::Text(text) => Some((text.galley.text().to_owned(), text.pos)),
        _ => None,
      })
      .collect();
  }

  fn has_text(&self, text: &str) -> bool {
    self.texts.iter().any(|(painted, _)| painted == text)
  }

  /// Clicks the `nth` painting of `text`, pressing in one frame and releasing in the next.
  fn click(&mut self, text: &str, nth: usize) {
    let at: egui::Pos2 = self
      .texts
      .iter()
      .filter(|(painted, _)| painted == text)
      .nth(nth)
      .map(|(_, at)| *at + egui::vec2(4.0, 6.0))
      .unwrap_or_else(|| panic!("'{text}' is not painted"));
    let button = |pressed: bool| egui::Event::PointerButton {
      pos: at,
      button: egui::PointerButton::Primary,
      pressed,
      modifiers: egui::Modifiers::NONE,
    };

    self.run(vec![egui::Event::PointerMoved(at), button(true)]);
    self.run(vec![button(false)]);
  }
}

#[test]
fn lists_the_first_category_and_tells_the_game_which_items_it_drew() {
  let mut drawn: Drawn = Drawn::new();

  assert!(drawn.has_text("Rifles (2)"));
  assert!(drawn.has_text("Medicine (1)"));
  assert!(drawn.has_text("AK-74"));
  assert!(drawn.has_text("Bread"));
  assert!(!drawn.has_text("Medkit"));
  assert_eq!(drawn.panel.get_items_mut().take_drawn(), [0, 1]);
}

#[test]
fn lists_the_category_clicked_and_gives_the_count_of_a_row_clicked() {
  let mut drawn: Drawn = Drawn::new();

  drawn.click("Medicine (1)", 0);

  assert!(drawn.has_text("Medkit"));
  assert!(!drawn.has_text("AK-74"));

  drawn.click("Give", 0);

  assert_eq!(
    drawn.panel.get_items_mut().take_asked(),
    [DevtoolsItemsRequest::Give { item: 2, count: 1 }]
  );
}

#[test]
fn puts_the_brief_before_the_other_name_and_never_repeats_the_title() {
  let mut drawn: Drawn = Drawn::new();

  drawn.panel.get_items_mut().items[1].name = String::from("bread");
  drawn.run(Vec::new());

  assert!(drawn.has_text("1.00 kg, 10 RU  wpn_ak74"));
  assert!(
    drawn.has_text("1.00 kg, 10 RU"),
    "an untranslated name shows its section once"
  );
}

#[test]
fn gives_nothing_while_refused() {
  let mut drawn: Drawn = Drawn::new();

  drawn.panel.get_items_mut().give_refusal = Some(String::from("No game"));
  drawn.run(Vec::new());
  drawn.click("Give", 0);

  assert!(drawn.panel.get_items_mut().take_asked().is_empty());
}

#[test]
fn shows_why_nothing_is_listed() {
  let mut drawn: Drawn = Drawn::new();

  drawn.panel.get_items_mut().absent = Some(String::from("No tree mounted"));
  drawn.run(Vec::new());

  assert!(drawn.has_text("No tree mounted"));
  assert!(drawn.panel.get_items_mut().take_drawn().is_empty());
}

#[test]
fn sizes_a_picture_by_its_cells_scaled_into_its_box() {
  let item = |cells: [u32; 2]| DevtoolsItem {
    cells,
    ..DevtoolsItem::default()
  };

  assert_eq!(
    DevtoolsItemsPanel::get_picture_size(&item([1, 1])),
    egui::vec2(20.0, 20.0)
  );
  assert_eq!(
    DevtoolsItemsPanel::get_picture_size(&item([2, 2])),
    egui::vec2(40.0, 40.0)
  );
  // Ten cells across is 200 points, halved to fit 110 by 40 and keep its shape.
  assert_eq!(
    DevtoolsItemsPanel::get_picture_size(&item([10, 2])),
    egui::vec2(110.0, 22.0)
  );
}
