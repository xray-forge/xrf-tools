use crate::console::devtools_console::DevtoolsConsole;
use crate::console::line::devtools_suggestion::DevtoolsSuggestion;

/// Lines the typed console completes and suggests from.
const LINES: [&str; 3] = ["settings list", "settings save", "status"];

/// Console typed into beside a button the keyboard could move to, its lines answered between builds as the game does.
#[derive(Default)]
struct Typed {
  context: egui::Context,
  console: DevtoolsConsole,
}

impl Typed {
  /// Creates the console opened and drawn, its line holding the keyboard.
  fn new() -> Self {
    let mut typed: Self = Self::default();

    typed.console.open();
    typed.build(Vec::new());
    typed
  }

  /// Builds one frame with `events`, then answers the line asked completed and the one typed.
  fn build(&mut self, events: Vec<egui::Event>) {
    let console: &mut DevtoolsConsole = &mut self.console;
    let input: egui::RawInput = egui::RawInput {
      events,
      ..egui::RawInput::default()
    };
    let mut output: egui::FullOutput = self.context.run_ui(input, |ui| {
      let _ = ui.button("before");

      console.show(ui);

      let _ = ui.button("after");
    });

    output.textures_delta.clear();

    if let Some(line) = console.take_completing() {
      console.complete(Self::complete(&line));
    }

    if let Some(line) = console.take_typed() {
      console.suggest(Self::suggest(&line));
    }
  }

  /// Types `text`, then presses each of `keys` in a frame of its own.
  fn enter(&mut self, text: &str, keys: &[egui::Key]) {
    if !text.is_empty() {
      self.build(vec![egui::Event::Text(text.to_owned())]);
    }

    for key in keys {
      self.press(*key, egui::Modifiers::NONE);
    }
  }

  /// Presses `key` under `modifiers` in a frame of its own, then draws the next.
  fn press(&mut self, key: egui::Key, modifiers: egui::Modifiers) {
    self.build(vec![egui::Event::Key {
      key,
      physical_key: None,
      pressed: true,
      repeat: false,
      modifiers,
    }]);
    self.build(Vec::new());
  }

  /// Returns the line as it would run, entering it.
  fn run(&mut self) -> String {
    self.enter("", &[egui::Key::Enter]);

    self.console.take_entered().join("; ")
  }

  /// Returns `line` as far as every line starting with it goes on alike.
  fn complete(line: &str) -> String {
    let mut found = LINES.into_iter().filter(|it| it.starts_with(line));
    let first: &str = found.next().unwrap_or(line);
    let shared: usize = found.fold(first.len(), |shared, it| {
      first
        .bytes()
        .zip(it.bytes())
        .take(shared)
        .take_while(|(left, right)| left == right)
        .count()
    });

    first[..shared].to_owned()
  }

  /// Returns the lines starting with `line`, none for an empty one.
  fn suggest(line: &str) -> Vec<DevtoolsSuggestion> {
    LINES
      .into_iter()
      .filter(|it| !line.is_empty() && it.starts_with(line) && *it != line)
      .map(|it| DevtoolsSuggestion {
        text: it.to_owned(),
        hint: String::new(),
        line: it.to_owned(),
      })
      .collect()
  }
}

/// Returns the id of a panel field drawn beside the console.
fn get_field_id() -> egui::Id {
  egui::Id::unique("panel_field")
}

/// Runs one frame of `console` in `context`, then `add_beside` as a panel would; texture changes are dropped.
fn run(context: &egui::Context, console: &mut DevtoolsConsole, mut add_beside: impl FnMut(&mut egui::Ui)) {
  let mut output: egui::FullOutput = context.run_ui(egui::RawInput::default(), |ui| {
    console.show(ui);
    add_beside(ui);
  });

  output.textures_delta.clear();
}

/// Draws the panel field.
fn add_field(ui: &mut egui::Ui) {
  let mut text: String = String::from("2048");

  ui.add(egui::TextEdit::singleline(&mut text).id(get_field_id()));
}

/// Returns whether the panel field has the keyboard.
fn has_field_keyboard(context: &egui::Context) -> bool {
  context.memory(|memory| memory.has_focus(get_field_id()))
}

#[test]
fn walks_the_lines_entered_with_up_and_down_and_types_on_where_it_stands() {
  let mut typed: Typed = Typed::new();

  for line in ["pause", "help", "step"] {
    typed.enter(line, &[]);

    assert_eq!(typed.run(), line, "typed straight after the one before");
  }

  typed.enter("", &[egui::Key::ArrowUp, egui::Key::ArrowUp]);
  typed.enter(" draw", &[]);

  assert_eq!(
    typed.run(),
    "help draw",
    "the second up goes on back, typing at its end"
  );

  typed.enter("mine", &[egui::Key::ArrowUp, egui::Key::ArrowUp]);
  typed.enter("", &[egui::Key::ArrowDown, egui::Key::ArrowDown, egui::Key::ArrowDown]);

  assert_eq!(typed.run(), "mine", "down past the last puts back the line being typed");

  typed.enter("", &[egui::Key::ArrowUp; 9]);

  assert_eq!(typed.run(), "pause", "up stops at the first");
}

#[test]
fn completes_with_tab_as_far_as_the_lines_agree_then_goes_round_them_and_enter_runs_the_one_shown() {
  let mut typed: Typed = Typed::new();

  // The same again: nothing of one completion is left in the way of the next.
  for _ in 0..3 {
    typed.enter("se", &[egui::Key::Tab, egui::Key::Tab]);

    assert_eq!(typed.run(), "settings list");
  }

  typed.enter("se", &[egui::Key::Tab, egui::Key::Tab, egui::Key::Tab]);

  assert_eq!(typed.run(), "settings save");

  typed.enter("se", &[egui::Key::Tab, egui::Key::Tab, egui::Key::Tab, egui::Key::Tab]);

  assert_eq!(typed.run(), "settings list", "round from the last to the first");

  typed.enter("se", &[]);
  typed.press(egui::Key::Tab, egui::Modifiers::SHIFT);

  assert_eq!(typed.run(), "settings save", "backwards from the last");

  typed.enter("sta", &[egui::Key::Tab]);

  assert_eq!(typed.run(), "status", "a single match whole");
}

#[test]
fn types_on_at_the_end_of_a_completed_line() {
  let mut typed: Typed = Typed::new();

  typed.enter("set", &[egui::Key::Tab]);
  typed.enter("sa", &[egui::Key::Tab]);

  assert_eq!(typed.run(), "settings save");
}

#[test]
fn moves_through_the_suggestions_with_the_arrows_and_goes_on_from_one_with_right() {
  let mut typed: Typed = Typed::new();

  typed.enter("s", &[egui::Key::ArrowDown, egui::Key::ArrowDown, egui::Key::ArrowUp]);

  assert_eq!(typed.run(), "settings list");

  typed.enter("s", &[egui::Key::ArrowUp, egui::Key::ArrowRight]);

  assert!(!typed.console.dismiss(), "nothing more to suggest from the whole line");

  assert_eq!(typed.run(), "status");
}

#[test]
fn dismissing_the_suggestions_puts_back_the_line_as_typed_and_leaves_the_arrows_to_the_history() {
  let mut typed: Typed = Typed::new();

  typed.enter("pause", &[]);
  typed.run();
  typed.enter("se", &[egui::Key::ArrowDown]);

  assert!(typed.console.dismiss());
  assert!(!typed.console.dismiss(), "none show any more");

  typed.build(Vec::new());
  typed.enter("", &[egui::Key::ArrowUp, egui::Key::ArrowDown]);
  typed.enter("t", &[]);

  assert_eq!(typed.run(), "set", "the line as typed, typed on");

  typed.enter("se", &[]);
  typed.console.dismiss();
  typed.enter("", &[egui::Key::ArrowUp]);

  assert_eq!(typed.run(), "set", "the arrow walks the history");
}

#[test]
fn keys_scrolling_the_log_leave_the_keyboard_in_the_line() {
  let mut typed: Typed = Typed::new();

  typed.enter("st", &[egui::Key::PageUp, egui::Key::PageDown]);
  typed.press(egui::Key::Home, egui::Modifiers::COMMAND);
  typed.press(egui::Key::End, egui::Modifiers::COMMAND);
  typed.enter("ep", &[]);

  assert_eq!(typed.run(), "step");
}

#[test]
fn opening_takes_the_keyboard_from_a_control_that_had_it() {
  let context: egui::Context = egui::Context::default();
  let mut console: DevtoolsConsole = DevtoolsConsole::default();

  run(&context, &mut console, |ui| {
    add_field(ui);
    ui.memory_mut(|memory| memory.request_focus(get_field_id()));
  });

  assert!(has_field_keyboard(&context));

  console.open();
  run(&context, &mut console, add_field);

  assert!(!has_field_keyboard(&context));
}

#[test]
fn leaves_the_keyboard_with_a_panels_field_and_takes_it_back_once_the_field_is_gone() {
  let context: egui::Context = egui::Context::default();
  let mut console: DevtoolsConsole = DevtoolsConsole::default();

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
