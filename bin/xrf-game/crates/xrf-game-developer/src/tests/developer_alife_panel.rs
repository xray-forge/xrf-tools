use std::time::Duration;

use crate::panel::alife::developer_alife::DeveloperAlife;
use crate::panel::alife::developer_alife_panel::DeveloperAlifePanel;
use crate::panel::alife::developer_alife_request::DeveloperAlifeRequest;
use crate::panel::developer_answer_age::DeveloperAnswerAge;
use crate::panel::developer_panel::DeveloperPanel;
use crate::panel::table::developer_table::DeveloperTable;
use crate::panel::table::developer_table_column::DeveloperTableColumn;

/// Screen tall enough for every open section, since egui paints only visible content.
const SCREEN: egui::Vec2 = egui::vec2(1600.0, 2000.0);

/// Panel over one status line, one update line, one nearby object and one squad, drawn frame by frame in its own
/// context.
struct Drawn {
  context: egui::Context,
  panel: DeveloperAlifePanel,
  /// Texts the last frame painted, with positions.
  texts: Vec<(String, egui::Pos2)>,
}

impl Drawn {
  fn new() -> Self {
    let mut panel: DeveloperAlifePanel = DeveloperAlifePanel::default();
    let mut objects: DeveloperTable = DeveloperTable::new(vec![
      DeveloperTableColumn::number("id"),
      DeveloperTableColumn::text("name"),
    ]);
    let mut squads: DeveloperTable = DeveloperTable::new(vec![
      DeveloperTableColumn::number("id"),
      DeveloperTableColumn::text("squad"),
    ]);

    let mut events: DeveloperTable = DeveloperTable::new(vec![
      DeveloperTableColumn::number("tick"),
      DeveloperTableColumn::number("id"),
      DeveloperTableColumn::text("event"),
    ]);

    objects.push(vec![String::from("12"), String::from("zat_stalker")]);
    squads.push(vec![String::from("900"), String::from("zat_squad")]);
    events.push(vec![
      String::from("4210"),
      String::from("17"),
      String::from("switched online"),
    ]);

    let alife: &mut DeveloperAlife = panel.get_alife_mut();

    alife.answer = DeveloperAnswerAge::Answered {
      age: Duration::from_millis(100),
    };
    alife.status = vec![String::from("1595 objects, 251 online")];
    alife.update = vec![String::from("Swept 1595 at tick 27")];
    alife.objects = objects;
    alife.squads = squads;
    alife.events = events;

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

  /// Draws one frame with `events`, keeping the painted texts.
  fn run(&mut self, events: Vec<egui::Event>) {
    let input: egui::RawInput = egui::RawInput {
      screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
      events,
      ..egui::RawInput::default()
    };
    let panel: &mut DeveloperAlifePanel = &mut self.panel;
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

  /// Clicks painted `text`, pressing in one frame and releasing in the next.
  fn click(&mut self, text: &str) {
    let at: egui::Pos2 = self
      .texts
      .iter()
      .find(|(painted, _)| painted == text)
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
fn opens_with_how_fresh_it_is_the_status_and_the_online_objects() {
  let drawn: Drawn = Drawn::new();

  assert!(drawn.has_text("Answered 0.1 s ago"));
  assert!(drawn.has_text("1595 objects, 251 online"));
  assert!(drawn.has_text("12  zat_stalker"));
  assert!(!drawn.has_text("Swept 1595 at tick 27"), "the last update is shut");
  assert!(!drawn.has_text("900  zat_squad"), "the squads are shut");
  assert!(!drawn.has_text("4210  17  switched online"), "the events are shut");
}

#[test]
fn shows_the_events_its_header_opens_asking_to_inspect_the_object_of_a_row_clicked() {
  let mut drawn: Drawn = Drawn::new();

  drawn.click("Events");

  assert!(drawn.has_text("tick  id  event"));
  assert!(drawn.has_text("4210  17  switched online"));

  drawn.click("4210  17  switched online");

  assert_eq!(
    drawn.panel.get_alife_mut().take_asked(),
    [DeveloperAlifeRequest::Event(0)]
  );

  drawn.panel.get_alife_mut().events = DeveloperTable::new(vec![DeveloperTableColumn::number("tick")]);
  drawn.run(Vec::new());

  assert!(drawn.has_text("A-Life told nothing yet"));
}

#[test]
fn says_why_its_lists_are_empty_where_they_could_not_be_read() {
  let mut drawn: Drawn = Drawn::new();
  let alife: &mut DeveloperAlife = drawn.panel.get_alife_mut();

  alife.unmeasured = Some(String::from("No list: no player"));
  alife.objects = DeveloperTable::new(vec![DeveloperTableColumn::number("id")]);
  drawn.run(Vec::new());

  assert!(drawn.has_text("No list: no player"));
  assert!(!drawn.has_text("No object online but the player"));
}

#[test]
fn shows_the_last_update_and_the_squads_their_headers_open() {
  let mut drawn: Drawn = Drawn::new();

  drawn.click("Squads near");
  drawn.click("Last update");

  assert!(drawn.has_text("Swept 1595 at tick 27"));
  assert!(drawn.has_text("900  zat_squad"));
  assert!(
    drawn.panel.get_alife_mut().take_asked().is_empty(),
    "a header asks nothing"
  );
}

#[test]
fn asks_to_inspect_the_object_or_the_squad_of_a_row_clicked() {
  let mut drawn: Drawn = Drawn::new();

  drawn.click("12  zat_stalker");

  assert_eq!(
    drawn.panel.get_alife_mut().take_asked(),
    [DeveloperAlifeRequest::Object(0)]
  );
  assert!(drawn.panel.get_alife_mut().take_asked().is_empty(), "taken once");

  drawn.click("Squads near");
  drawn.click("900  zat_squad");

  assert_eq!(
    drawn.panel.get_alife_mut().take_asked(),
    [DeveloperAlifeRequest::Squad(0)]
  );
}

#[test]
fn asks_nothing_for_a_click_on_a_tables_header() {
  let mut drawn: Drawn = Drawn::new();

  drawn.click("id  name");

  assert!(drawn.panel.get_alife_mut().take_asked().is_empty());
}
