use crate::console::developer_console::DeveloperConsole;
use crate::console::developer_suggestion::DeveloperSuggestion;

/// The id of a field of a panel's own, drawn beside the console.
fn get_field_id() -> egui::Id {
  egui::Id::unique("panel_field")
}

/// Runs one frame of `console` in `context`, then `add_beside` as a panel draws beside it; the frame's texture
/// changes let go.
fn run(context: &egui::Context, console: &mut DeveloperConsole, mut add_beside: impl FnMut(&mut egui::Ui)) {
  let mut output: egui::FullOutput = context.run_ui(egui::RawInput::default(), |ui| {
    console.show(ui);
    add_beside(ui);
  });

  output.textures_delta.clear();
}

/// Runs one frame of `console` in `context` with `key` pressed.
fn press(context: &egui::Context, console: &mut DeveloperConsole, key: egui::Key) {
  let input: egui::RawInput = egui::RawInput {
    events: vec![egui::Event::Key {
      key,
      physical_key: None,
      pressed: true,
      repeat: false,
      modifiers: egui::Modifiers::NONE,
    }],
    ..egui::RawInput::default()
  };
  let mut output: egui::FullOutput = context.run_ui(input, |ui| {
    console.show(ui);
  });

  output.textures_delta.clear();
}

/// Draws the panel's field.
fn add_field(ui: &mut egui::Ui) {
  let mut text: String = String::from("2048");

  ui.add(egui::TextEdit::singleline(&mut text).id(get_field_id()));
}

/// Whether the panel's field has the keyboard.
fn has_field_keyboard(context: &egui::Context) -> bool {
  context.memory(|memory| memory.has_focus(get_field_id()))
}

#[test]
fn takes_the_line_a_picked_suggestion_makes_past_the_words_typed_before_it() {
  let context: egui::Context = egui::Context::default();
  let mut console: DeveloperConsole = DeveloperConsole::default();
  let suggestion = |text: &str| DeveloperSuggestion {
    text: String::from(text),
    hint: String::new(),
    line: format!("draw {text} "),
  };

  run(&context, &mut console, |_| {});
  console.suggest(vec![suggestion("smarts"), suggestion("squads")]);
  press(&context, &mut console, egui::Key::ArrowDown);
  press(&context, &mut console, egui::Key::ArrowDown);
  press(&context, &mut console, egui::Key::Tab);

  assert_eq!(console.take_typed().as_deref(), Some("draw squads "));
}

#[test]
fn leaves_the_keyboard_with_a_panels_field_and_takes_it_back_once_the_field_is_gone() {
  let context: egui::Context = egui::Context::default();
  let mut console: DeveloperConsole = DeveloperConsole::default();

  run(&context, &mut console, add_field);

  assert!(!has_field_keyboard(&context), "the line has the keyboard first");

  // As a click on it gives it the keyboard.
  run(&context, &mut console, |ui| {
    add_field(ui);
    ui.memory_mut(|memory| memory.request_focus(get_field_id()));
  });

  assert!(has_field_keyboard(&context));

  run(&context, &mut console, add_field);
  run(&context, &mut console, add_field);

  assert!(
    has_field_keyboard(&context),
    "the line leaves it there while the field is drawn"
  );

  // A field no longer drawn, its section shut, loses the keyboard to egui, and the line takes it back.
  run(&context, &mut console, |_| {});
  run(&context, &mut console, |_| {});

  assert!(
    context.memory(|memory| memory.focused().is_some_and(|id| id != get_field_id())),
    "the line has the keyboard again"
  );
}
