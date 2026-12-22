use std::time::Duration;

use crate::panel::creatures::devtools_creatures_panel::DevtoolsCreaturesPanel;
use crate::panel::devtools_answer_age::DevtoolsAnswerAge;
use crate::panel::devtools_panel::DevtoolsPanel;
use crate::panel::devtools_panel_kind::DevtoolsPanelKind;
use crate::panel::table::devtools_table::DevtoolsTable;
use crate::panel::table::devtools_table_column::DevtoolsTableColumn;

/// Draws `panel` for a frame with `events` in `context` and returns the texts painted with their positions.
fn draw(
  context: &egui::Context,
  panel: &mut DevtoolsCreaturesPanel,
  events: Vec<egui::Event>,
) -> Vec<(String, egui::Pos2)> {
  let input: egui::RawInput = egui::RawInput {
    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1600.0, 2000.0))),
    events,
    ..egui::RawInput::default()
  };
  let mut output: egui::FullOutput = context.run_ui(input, |ui| panel.show(ui));

  output.textures_delta.clear();
  output
    .shapes
    .into_iter()
    .filter_map(|clipped| match clipped.shape {
      egui::Shape::Text(text) => Some((text.galley.text().to_owned(), text.pos)),
      _ => None,
    })
    .collect()
}

#[test]
fn shows_the_summary_and_the_creatures_and_asks_for_the_row_clicked() {
  let context: egui::Context = egui::Context::default();
  let mut panel: DevtoolsCreaturesPanel = DevtoolsCreaturesPanel::new(DevtoolsPanelKind::Paths, "None");
  let mut creatures: DevtoolsTable = DevtoolsTable::new(vec![
    DevtoolsTableColumn::number("id"),
    DevtoolsTableColumn::text("name"),
  ]);

  creatures.push(vec![String::from("12"), String::from("zat_stalker")]);

  let listed = panel.get_creatures_mut();

  listed.answer = DevtoolsAnswerAge::Answered {
    age: Duration::from_millis(100),
  };
  listed.summary = vec![String::from("1 walking")];
  listed.nearest = creatures;
  context.all_styles_mut(|style| style.animation_time = 0.0);

  let texts: Vec<(String, egui::Pos2)> = draw(&context, &mut panel, Vec::new());
  let find = |text: &str| texts.iter().find(|(painted, _)| painted == text).map(|(_, at)| *at);

  assert!(find("Answered 0.1 s ago").is_some() && find("1 walking").is_some());

  let at: egui::Pos2 = find("12  zat_stalker").expect("the row") + egui::vec2(4.0, 6.0);
  let button = |pressed: bool| egui::Event::PointerButton {
    pos: at,
    button: egui::PointerButton::Primary,
    pressed,
    modifiers: egui::Modifiers::NONE,
  };

  draw(&context, &mut panel, vec![egui::Event::PointerMoved(at), button(true)]);
  draw(&context, &mut panel, vec![button(false)]);

  assert_eq!(panel.get_creatures_mut().take_asked(), [0]);
  assert!(panel.get_creatures_mut().take_asked().is_empty(), "taken once");
}
