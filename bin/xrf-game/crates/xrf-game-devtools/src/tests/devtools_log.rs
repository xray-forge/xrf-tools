use log::Level;

use crate::console::devtools_entry::DevtoolsEntry;
use crate::console::devtools_entry_kind::DevtoolsEntryKind;
use crate::console::devtools_filter::DevtoolsFilter;
use crate::console::devtools_log::DevtoolsLog;

fn record(level: Level, target: &str, text: &str) -> DevtoolsEntry {
  DevtoolsEntry {
    kind: DevtoolsEntryKind::Log {
      level,
      target: String::from(target),
    },
    text: String::from(text),
  }
}

fn line(kind: DevtoolsEntryKind, text: &str) -> DevtoolsEntry {
  DevtoolsEntry {
    kind,
    text: String::from(text),
  }
}

/// Returns the shown entry texts, oldest first.
fn read_shown(log: &DevtoolsLog) -> Vec<String> {
  (0..log.count_shown())
    .filter_map(|index| log.get_shown(index))
    .map(|entry| entry.text.clone())
    .collect()
}

/// Creates a log with a record of each level, an entered line, its answer and a failure.
fn create_mixed() -> DevtoolsLog {
  let mut log: DevtoolsLog = DevtoolsLog::default();

  log.push(record(Level::Debug, "xrf_world::sound", "a voice started"));
  log.push(record(Level::Info, "xrf_game::session", "New game starts"));
  log.push(record(Level::Warn, "xrf_game::config", "a key is missing"));
  log.push(record(Level::Error, "xrf_renderer::pass", "a pass failed"));
  log.push(line(DevtoolsEntryKind::Echo { by: None }, "status"));
  log.push(line(DevtoolsEntryKind::Answer, "Tick 980"));
  log.push(line(DevtoolsEntryKind::Failure, "Unknown command 'stauts'"));

  log
}

#[test]
fn shows_records_from_info_up_and_every_kind_by_default() {
  let log: DevtoolsLog = create_mixed();

  assert_eq!(log.get_filter(), &DevtoolsFilter::default());
  assert_eq!(
    read_shown(&log),
    vec![
      "New game starts",
      "a key is missing",
      "a pass failed",
      "status",
      "Tick 980",
      "Unknown command 'stauts'"
    ]
  );
}

#[test]
fn shows_records_from_the_level_chosen_up_and_lines_whatever_it_is() {
  let mut log: DevtoolsLog = create_mixed();

  log.set_filter(DevtoolsFilter {
    level: Level::Warn,
    ..DevtoolsFilter::default()
  });

  assert_eq!(
    read_shown(&log),
    vec![
      "a key is missing",
      "a pass failed",
      "status",
      "Tick 980",
      "Unknown command 'stauts'"
    ]
  );

  log.set_filter(DevtoolsFilter {
    level: Level::Debug,
    ..DevtoolsFilter::default()
  });

  assert_eq!(read_shown(&log).first().map(String::as_str), Some("a voice started"));
}

#[test]
fn writes_every_row_that_shows_as_drawn_for_a_copy() {
  let mut log: DevtoolsLog = create_mixed();

  log.set_filter(DevtoolsFilter {
    level: Level::Warn,
    ..DevtoolsFilter::default()
  });

  assert_eq!(
    log.format_shown(),
    "WARN  a key is missing\nERROR a pass failed\n> status\nTick 980\nUnknown command 'stauts'"
  );
  assert_eq!(DevtoolsLog::default().format_shown(), "");
}

#[test]
fn shows_the_lines_and_their_answers_alone_when_asked() {
  let mut log: DevtoolsLog = create_mixed();

  log.set_filter(DevtoolsFilter {
    is_answers_only: true,
    ..DevtoolsFilter::default()
  });

  assert_eq!(read_shown(&log), vec!["status", "Tick 980", "Unknown command 'stauts'"]);
}

#[test]
fn matches_the_text_against_message_and_target_case_aside() {
  let mut log: DevtoolsLog = create_mixed();

  log.set_filter(DevtoolsFilter {
    text: String::from("CONFIG"),
    ..DevtoolsFilter::default()
  });

  assert_eq!(read_shown(&log), vec!["a key is missing"], "by the target");

  log.set_filter(DevtoolsFilter {
    text: String::from("tick"),
    ..DevtoolsFilter::default()
  });

  assert_eq!(read_shown(&log), vec!["Tick 980"], "by an answer's text");
}

#[test]
fn weighs_each_entry_as_it_comes_against_the_filter_set() {
  let mut log: DevtoolsLog = DevtoolsLog::default();

  log.set_filter(DevtoolsFilter {
    level: Level::Warn,
    ..DevtoolsFilter::default()
  });
  log.push(record(Level::Info, "xrf_game", "hidden"));
  log.push(record(Level::Warn, "xrf_game", "shown"));

  assert_eq!(read_shown(&log), vec!["shown"]);
}

#[test]
fn lets_the_oldest_go_once_full_keeping_what_shows_in_step() {
  let mut log: DevtoolsLog = DevtoolsLog::default();

  // Every other entry is a debug record the default hides, so the shown rows thin out as the ring wraps.
  for index in 0..DevtoolsLog::ENTRIES + 10 {
    let level: Level = if index % 2 == 0 { Level::Info } else { Level::Debug };

    log.push(record(level, "xrf_game", &index.to_string()));
  }

  let shown: Vec<String> = read_shown(&log);

  assert_eq!(shown.len(), DevtoolsLog::ENTRIES / 2);
  assert_eq!(shown.first().map(String::as_str), Some("10"));
  assert_eq!(
    shown.last().map(String::as_str),
    Some((DevtoolsLog::ENTRIES + 8).to_string().as_str())
  );

  log.set_filter(DevtoolsFilter {
    level: Level::Debug,
    ..DevtoolsFilter::default()
  });

  assert_eq!(log.count_shown(), DevtoolsLog::ENTRIES);
  assert_eq!(read_shown(&log).first().map(String::as_str), Some("10"));
}

#[test]
fn keeps_a_text_of_many_lines_as_a_row_a_line_of_its_kind() {
  let mut log: DevtoolsLog = DevtoolsLog::default();

  log.push(line(DevtoolsEntryKind::Answer, "first\r\nsecond"));

  assert_eq!(read_shown(&log), vec!["first", "second"]);
  assert_eq!(
    log.get_shown(1).map(|entry| &entry.kind),
    Some(&DevtoolsEntryKind::Answer)
  );
}

#[test]
fn steps_its_filters_level_and_switches_its_kinds_weighing_the_entries_again() {
  let mut log: DevtoolsLog = create_mixed();

  // Info, then debug: the debug record shows too.
  log.step_level();

  assert_eq!(log.get_filter().level, Level::Debug);
  assert_eq!(log.count_shown(), 7);

  log.switch_answers_only();

  assert_eq!(read_shown(&log), vec!["status", "Tick 980", "Unknown command 'stauts'"]);

  log.switch_answers_only();

  assert_eq!(log.count_shown(), 7);
}

#[test]
fn writes_a_row_as_the_drawer_shows_it() {
  assert_eq!(
    DevtoolsLog::format_row(&record(Level::Error, "xrf_renderer", "a pass failed")),
    "ERROR a pass failed"
  );
  assert_eq!(
    DevtoolsLog::format_row(&line(DevtoolsEntryKind::Echo { by: None }, "status")),
    "> status"
  );
  assert_eq!(DevtoolsLog::format_row(&line(DevtoolsEntryKind::Failure, "no")), "no");
  assert_eq!(
    DevtoolsLog::format_row(&line(
      DevtoolsEntryKind::Echo {
        by: Some(String::from("bridge"))
      },
      "pause on"
    )),
    "bridge> pause on"
  );
}

#[test]
fn finds_a_line_by_who_ran_it() {
  let filter: DevtoolsFilter = DevtoolsFilter {
    text: String::from("bridge"),
    ..DevtoolsFilter::default()
  };
  let by_bridge: DevtoolsEntry = line(
    DevtoolsEntryKind::Echo {
      by: Some(String::from("bridge")),
    },
    "pause on",
  );

  assert!(filter.shows(&by_bridge, &filter.get_lower_text()));
  assert!(!filter.shows(
    &line(DevtoolsEntryKind::Echo { by: None }, "pause on"),
    &filter.get_lower_text()
  ));
}

#[test]
fn steps_the_minimum_level_down_and_round() {
  let mut filter: DevtoolsFilter = DevtoolsFilter::default();
  let mut levels: Vec<Level> = Vec::new();

  for _ in 0..4 {
    filter.step_level();
    levels.push(filter.level);
  }

  assert_eq!(levels, vec![Level::Debug, Level::Error, Level::Warn, Level::Info]);
}

#[test]
fn keeps_info_and_up_whatever_it_shows_and_debug_only_while_it_shows_it() {
  let kept = |level: Level| -> Level {
    DevtoolsFilter {
      level,
      ..DevtoolsFilter::default()
    }
    .get_kept_level()
  };

  // A filter raised to warnings or errors still keeps info, so lowering it again shows what came meanwhile.
  assert_eq!(kept(Level::Error), Level::Info);
  assert_eq!(kept(Level::Warn), Level::Info);
  assert_eq!(kept(Level::Info), Level::Info);
  assert_eq!(kept(Level::Debug), Level::Debug);
}
