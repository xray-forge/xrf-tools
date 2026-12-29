use crate::panel::about::devtools_about::DevtoolsAbout;
use crate::panel::about::devtools_about_panel::DevtoolsAboutPanel;
use crate::panel::about::devtools_about_section::DevtoolsAboutSection;
use crate::panel::devtools_panel::DevtoolsPanel;
use crate::panel::property::devtools_property::DevtoolsProperty;

fn row(label: &str, value: &str) -> DevtoolsProperty {
  DevtoolsProperty {
    label: String::from(label),
    value: String::from(value),
  }
}

fn build(context: &egui::Context, panel: &mut DevtoolsAboutPanel, events: Vec<egui::Event>) -> egui::FullOutput {
  let input: egui::RawInput = egui::RawInput {
    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1600.0, 2000.0))),
    events,
    ..egui::RawInput::default()
  };
  let mut output: egui::FullOutput = context.run_ui(input, |ui| panel.show(ui));

  output.textures_delta.clear();
  output
}

fn list_texts(output: &egui::FullOutput) -> Vec<(String, egui::Pos2)> {
  output
    .shapes
    .iter()
    .filter_map(|clipped| match &clipped.shape {
      egui::Shape::Text(text) => Some((text.galley.text().to_owned(), text.pos)),
      _ => None,
    })
    .collect()
}

#[test]
fn shows_each_sections_values_in_a_column_and_copies_everything() {
  let mut panel: DevtoolsAboutPanel = DevtoolsAboutPanel::default();
  let context: egui::Context = egui::Context::default();

  *panel.get_about_mut() = DevtoolsAbout {
    sections: vec![DevtoolsAboutSection {
      title: String::from("Game"),
      rows: vec![row("Level", "zaton"), row("Difficulties", "gameplay = veteran")],
    }],
    text: String::from("Game\n  Level: zaton\n"),
  };

  build(&context, &mut panel, Vec::new());

  let texts: Vec<(String, egui::Pos2)> = list_texts(&build(&context, &mut panel, Vec::new()));
  let find = |text: &str| -> egui::Pos2 {
    texts
      .iter()
      .find(|(painted, _)| painted == text)
      .unwrap_or_else(|| panic!("'{text}' in {texts:?}"))
      .1
  };

  find("Game");
  assert_eq!(find("zaton").x, find("gameplay = veteran").x);

  let copy: egui::Pos2 = find("Copy all") + egui::vec2(4.0, 4.0);
  let press = |pressed: bool| egui::Event::PointerButton {
    pos: copy,
    button: egui::PointerButton::Primary,
    pressed,
    modifiers: egui::Modifiers::default(),
  };
  let clicked: egui::FullOutput = build(
    &context,
    &mut panel,
    vec![egui::Event::PointerMoved(copy), press(true), press(false)],
  );

  assert!(
    clicked
      .platform_output
      .commands
      .iter()
      .any(|command| matches!(command, egui::OutputCommand::CopyText(text) if text == "Game\n  Level: zaton\n")),
    "{:?}",
    clicked.platform_output.commands
  );
}
