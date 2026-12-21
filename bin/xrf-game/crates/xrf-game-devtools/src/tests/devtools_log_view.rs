use log::Level;

use crate::console::devtools_entry::DevtoolsEntry;
use crate::console::devtools_entry_kind::DevtoolsEntryKind;
use crate::console::devtools_log::DevtoolsLog;
use crate::console::devtools_log_scroll::DevtoolsLogScroll;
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

/// Draws `log`'s rows once in a view 200 points high, returning the texts of those painted in it, top first.
fn list_rows(context: &egui::Context, view: &mut DevtoolsLogView, log: &DevtoolsLog) -> Vec<String> {
  let input: egui::RawInput = egui::RawInput {
    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(640.0, 400.0))),
    ..egui::RawInput::default()
  };
  let mut output: egui::FullOutput = context.run_ui(input, |ui| view.show_rows(log, ui, 200.0));

  output.textures_delta.clear();
  output
    .shapes
    .into_iter()
    .filter_map(|clipped| match clipped.shape {
      egui::Shape::Text(text) if clipped.clip_rect.contains_rect(text.visual_bounding_rect()) => {
        Some(text.galley.text().to_owned())
      }
      _ => None,
    })
    .collect()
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
fn scrolls_the_rows_a_page_or_to_an_end_and_follows_the_newest_from_the_bottom() {
  let context: egui::Context = egui::Context::default();
  let mut view: DevtoolsLogView = DevtoolsLogView::default();
  let mut log: DevtoolsLog = DevtoolsLog::default();
  let push = |log: &mut DevtoolsLog, number: usize| {
    log.push(DevtoolsEntry {
      kind: DevtoolsEntryKind::Answer,
      text: format!("row {number}"),
    });
  };

  for number in 0..100 {
    push(&mut log, number);
  }

  // Scrolls as asked, the rows standing there from the next build.
  let scroll = |view: &mut DevtoolsLogView, log: &DevtoolsLog, scroll: Option<DevtoolsLogScroll>| {
    if let Some(scroll) = scroll {
      view.scroll(scroll);
    }

    list_rows(&context, view, log);
    list_rows(&context, view, log)
  };
  let is_shown = |rows: &[String], row: &str| rows.iter().any(|it| it == row);
  let get_number = |row: Option<&String>| -> Option<usize> { row?.strip_prefix("row ")?.parse().ok() };

  let bottom: Vec<String> = scroll(&mut view, &log, None);

  assert!(is_shown(&bottom, "row 99"), "{bottom:?}");

  let paged: Vec<String> = scroll(&mut view, &log, Some(DevtoolsLogScroll::PageUp));

  assert!(!is_shown(&paged, "row 99"), "{paged:?}");
  assert!(
    get_number(paged.last()).map(|last| last + 1) >= get_number(bottom.first()),
    "no row between the pages is passed unseen: {paged:?}, {bottom:?}"
  );

  push(&mut log, 100);

  assert_eq!(
    scroll(&mut view, &log, None),
    paged,
    "a new row leaves the ones read in place"
  );

  let down: Vec<String> = scroll(&mut view, &log, Some(DevtoolsLogScroll::PageDown));

  assert!(is_shown(&down, "row 98"), "{down:?}");
  assert!(is_shown(
    &scroll(&mut view, &log, Some(DevtoolsLogScroll::Top)),
    "row 0"
  ));
  assert!(is_shown(
    &scroll(&mut view, &log, Some(DevtoolsLogScroll::Bottom)),
    "row 100"
  ));

  push(&mut log, 101);

  assert!(
    is_shown(&scroll(&mut view, &log, None), "row 101"),
    "at the bottom, the newest is followed"
  );
}

#[test]
fn leaves_the_filter_alone_for_a_key_without_control() {
  let context: egui::Context = egui::Context::default();
  let mut view: DevtoolsLogView = DevtoolsLogView::default();
  let mut log: DevtoolsLog = create_log();

  run(&context, &mut view, &mut log, &[egui::Key::L], egui::Modifiers::NONE);

  assert_eq!(log.get_filter().level, Level::Info);
}
