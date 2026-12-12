use log::Level;

use crate::console::devtools_entry::DevtoolsEntry;
use crate::console::devtools_entry_kind::DevtoolsEntryKind;
use crate::console::devtools_log::DevtoolsLog;
use crate::console::devtools_log_view::DevtoolsLogView;

/// Control as the layer derives it from the left Control key.
const CONTROL: egui::Modifiers = egui::Modifiers::CTRL.plus(egui::Modifiers::COMMAND);

/// Runs one frame of `view` over `log` handling its keys, with `keys` pressed under `modifiers`; texture changes are
/// dropped.
fn run(
  context: &egui::Context,
  view: &mut DevtoolsLogView,
  log: &mut DevtoolsLog,
  keys: &[egui::Key],
  modifiers: egui::Modifiers,
) {
  let input: egui::RawInput = egui::RawInput {
    events: keys
      .iter()
      .map(|key| egui::Event::Key {
        key: *key,
        physical_key: Some(*key),
        pressed: true,
        repeat: false,
        modifiers,
      })
      .collect(),
    ..egui::RawInput::default()
  };
  let mut output: egui::FullOutput = context.run_ui(input, |ui| view.take_keys(log, ui));

  output.textures_delta.clear();
}

/// Runs one frame with `keys` pressed under Control.
fn press(context: &egui::Context, view: &mut DevtoolsLogView, log: &mut DevtoolsLog, keys: &[egui::Key]) {
  run(context, view, log, keys, CONTROL);
}

fn create_log() -> DevtoolsLog {
  let mut log: DevtoolsLog = DevtoolsLog::default();

  log.push(DevtoolsEntry {
    kind: DevtoolsEntryKind::Log {
      level: Level::Info,
      target: String::from("xrf_game"),
    },
    text: String::from("New game starts"),
  });
  log.push(DevtoolsEntry {
    kind: DevtoolsEntryKind::Answer,
    text: String::from("Tick 980"),
  });

  log
}

#[test]
fn steps_the_level_down_with_control_and_l() {
  let context: egui::Context = egui::Context::default();
  let mut view: DevtoolsLogView = DevtoolsLogView::default();
  let mut log: DevtoolsLog = create_log();

  press(&context, &mut view, &mut log, &[egui::Key::L]);

  assert_eq!(log.get_filter().level, Level::Debug);
  assert!(!view.is_filtering());
}

#[test]
fn switches_to_the_answers_alone_and_back_with_control_and_o() {
  let context: egui::Context = egui::Context::default();
  let mut view: DevtoolsLogView = DevtoolsLogView::default();
  let mut log: DevtoolsLog = create_log();

  press(&context, &mut view, &mut log, &[egui::Key::O]);

  assert!(log.get_filter().is_answers_only);
  assert_eq!(log.count_shown(), 1);

  press(&context, &mut view, &mut log, &[egui::Key::O]);

  assert!(!log.get_filter().is_answers_only);
  assert_eq!(log.count_shown(), 2);
}

#[test]
fn moves_the_keyboard_to_the_filters_text_and_back_with_control_and_f() {
  let context: egui::Context = egui::Context::default();
  let mut view: DevtoolsLogView = DevtoolsLogView::default();
  let mut log: DevtoolsLog = create_log();

  press(&context, &mut view, &mut log, &[egui::Key::F]);

  assert!(view.is_filtering());

  press(&context, &mut view, &mut log, &[egui::Key::F]);

  assert!(!view.is_filtering());

  // Closing the drawer gives the keyboard back to the line, wherever it was.
  press(&context, &mut view, &mut log, &[egui::Key::F]);
  view.stop_filtering();

  assert!(!view.is_filtering());
}

#[test]
fn leaves_the_filter_alone_for_a_key_without_control() {
  let context: egui::Context = egui::Context::default();
  let mut view: DevtoolsLogView = DevtoolsLogView::default();
  let mut log: DevtoolsLog = create_log();

  run(&context, &mut view, &mut log, &[egui::Key::L], egui::Modifiers::NONE);

  assert_eq!(log.get_filter().level, Level::Info);
}
