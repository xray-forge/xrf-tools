use std::cell::Cell;
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use xrf_game_console::{ConsoleAnswer, ConsoleReply};
use xrf_game_devtools::{
  DevtoolsGraphics, DevtoolsGraphicsRequest, DevtoolsProcessMemory, DevtoolsSetting, DevtoolsSettingChoice,
};
use xrf_game_presentation::{GameConsole, GameFrameTimes, GameMainTimes, GameMemoryView, GameWindowInput};
use xrf_game_settings::{GameLoadedSettings, GamePreset, GameSettingsGroup, GameSettingsStore};
use xrf_renderer_contract::{RenderFrameReport, RenderMemoryReport};
use xrf_setting_schema::{SettingField, SettingKind, SettingValue};

use crate::devtools::game_graphics_panel::GameGraphicsPanel;
use crate::devtools::game_panel_ask::GamePanelAsk;
use crate::devtools::game_panel_context::GamePanelContext;
use crate::devtools::game_panel_settings::GamePanelSettings;
use crate::devtools::game_panel_source::GamePanelSource;
use crate::memory::game_process_memory::GameProcessMemory;
use crate::tests::fixtures::{console, create_lent, lend_play};
use crate::timing::game_main_times_text::GameMainTimesText;

/// Returns the value `graphics` shows for the setting at `path`; `None` when absent or unset.
fn find_value<'a>(graphics: &'a DevtoolsGraphics, path: &str) -> Option<&'a SettingValue> {
  graphics
    .get_settings()
    .iter()
    .find(|setting| setting.path == path)
    .and_then(|setting| setting.value.as_ref())
}

/// Creates the panel lend over `store`, `frame_times` and `report` with no game running.
fn lend<'a>(
  store: &'a GameSettingsStore,
  frame_times: &'a Mutex<GameFrameTimes>,
  report: Option<Arc<RenderFrameReport>>,
) -> GamePanelContext<'a> {
  GamePanelContext {
    frame_report: report,
    ..create_lent(store, frame_times)
  }
}

/// Takes the console lines `panel` asked since the last call.
fn take_lines(panel: &mut GameGraphicsPanel) -> Vec<String> {
  panel
    .take_asks()
    .into_iter()
    .map(|ask| match ask {
      GamePanelAsk::Console(line) => line,
    })
    .collect()
}

#[test]
fn fills_the_strip_the_report_and_the_render_view_and_upscaling_settings() {
  let mut panel: GameGraphicsPanel = GameGraphicsPanel::default();
  let store: GameSettingsStore = GameSettingsStore::new(GameLoadedSettings::default(), Vec::new());
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());
  let report: Arc<RenderFrameReport> = Arc::new(RenderFrameReport {
    cpu_time: 4.0,
    ..RenderFrameReport::default()
  });

  frame_times.lock().expect("the times").push(&[16.0, 17.0, 40.0]);
  panel.fill(&lend(&store, &frame_times, Some(report)));

  let graphics: &mut DevtoolsGraphics = panel.get_view_mut().get_graphics_mut();

  assert_eq!(graphics.get_strip().times, [16.0, 17.0, 40.0]);
  assert_eq!(graphics.get_strip().median, 17.0);
  assert!(graphics.get_strip().summary.starts_with("3 frames over 0.1 s"));
  assert_eq!(graphics.get_report().map(|report| report.cpu_time), Some(4.0));
  assert!(!graphics.is_gpu_timed());
  assert_eq!(
    find_value(graphics, "render.is_gpu_timed"),
    Some(&SettingValue::Flag(false))
  );
  assert_eq!(
    find_value(graphics, "render.texture_lod"),
    Some(&SettingValue::Whole(0))
  );
  assert!(
    graphics.get_settings().iter().all(|setting| {
      ["render.", "view.", "upscaling.", "world."]
        .iter()
        .any(|group| setting.path.starts_with(group))
    }),
    "no window or input setting"
  );
}

/// A memory view counting its asks, each answered with `allocated` bytes.
struct CountedView {
  asks: Cell<u32>,
  allocated: u64,
}

impl GameMemoryView for CountedView {
  fn describe_memory(&self) -> Receiver<Option<RenderMemoryReport>> {
    let (reply, answer) = mpsc::channel();

    self.asks.set(self.asks.get() + 1);
    // The receiver holds the answer whatever becomes of the sender.
    let _ = reply.send(Some(RenderMemoryReport {
      allocated: Some(self.allocated),
      ..RenderMemoryReport::default()
    }));

    answer
  }
}

#[test]
fn walks_the_gpu_memory_only_while_its_section_shows_and_at_most_twice_a_second() {
  let mut panel: GameGraphicsPanel = GameGraphicsPanel::default();
  let store: GameSettingsStore = GameSettingsStore::new(GameLoadedSettings::default(), Vec::new());
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());
  let view: CountedView = CountedView {
    asks: Cell::new(0),
    allocated: 7,
  };
  let start: Instant = Instant::now();
  let fill = |panel: &mut GameGraphicsPanel, after: Duration| {
    panel.fill(&GamePanelContext {
      memory_view: &view,
      now: start + after,
      ..create_lent(&store, &frame_times)
    });
  };

  fill(&mut panel, Duration::ZERO);
  assert_eq!(view.asks.get(), 0, "a closed section asks nothing");

  panel.get_view_mut().get_graphics_mut().note_memory_shown();
  fill(&mut panel, Duration::ZERO);
  assert_eq!(view.asks.get(), 1, "a shown section asks");

  panel.get_view_mut().get_graphics_mut().note_memory_shown();
  fill(&mut panel, Duration::from_millis(100));
  assert_eq!(view.asks.get(), 1, "not again within its period");
  assert_eq!(
    panel
      .get_view_mut()
      .get_graphics_mut()
      .get_memory()
      .and_then(|memory| memory.allocated),
    Some(7),
    "the answer handed over"
  );

  panel.get_view_mut().get_graphics_mut().note_memory_shown();
  fill(&mut panel, Duration::from_millis(600));
  assert_eq!(view.asks.get(), 2, "again once its period passed");

  fill(&mut panel, Duration::from_millis(1_200));
  assert_eq!(view.asks.get(), 2, "a section closed since asks nothing");
}

#[test]
fn lists_each_setting_with_what_its_schema_says_it_takes() {
  let mut panel: GameGraphicsPanel = GameGraphicsPanel::default();
  let store: GameSettingsStore = GameSettingsStore::new(GameLoadedSettings::default(), Vec::new());
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());

  panel.fill(&lend(&store, &frame_times, None));

  let graphics: &mut DevtoolsGraphics = panel.get_view_mut().get_graphics_mut();
  let find_field = |path: &str| -> Option<SettingField> {
    graphics
      .get_settings()
      .iter()
      .find(|setting| setting.path == path)
      .map(|setting| setting.field.clone())
  };
  let find_kind = |path: &str| find_field(path).map(|field| field.kind);

  assert_eq!(find_kind("view.grass.is_shadowed"), Some(SettingKind::Flag));
  assert!(matches!(
    find_kind("view.display_transform"),
    Some(SettingKind::Choice { values }) if values.iter().any(|value| value == "pbrNeutral")
  ));
  assert!(matches!(
    find_kind("render.texture_lod"),
    Some(SettingKind::Number(number)) if number.is_integer
  ));
  assert!(
    graphics
      .get_settings()
      .iter()
      .filter(|setting| setting.path.starts_with("world."))
      .all(|setting| matches!(setting.field.kind, SettingKind::Number(_))),
    "the world's settings are numbers its schema bounds, drawn as sliders"
  );
  assert_eq!(find_kind("render.is_gpu_timed"), Some(SettingKind::Flag));
  assert!(matches!(
    find_field("render.frame_rate.background_limit"),
    Some(SettingField { kind: SettingKind::Number(number), none: Some(_), .. }) if number.is_integer
  ));
  assert!(matches!(
    find_field("render.backend"),
    Some(SettingField {
      kind: SettingKind::Choice { .. },
      none: Some(_),
      ..
    })
  ));
  assert!(matches!(
    find_kind("render.time_slice_budget"),
    Some(SettingKind::Number(_))
  ));
  assert!(matches!(
    find_field("view.corrections.gamma"),
    Some(SettingField { kind: SettingKind::Number(number), is_tuning: true, .. }) if number.min == 0.5
  ));
  assert!(matches!(
    find_field("view.corrections.grading"),
    Some(SettingField {
      kind: SettingKind::List { least: 3, most: 3, .. },
      is_tuning: true,
      ..
    })
  ));
  assert!(
    [
      "view.bloom.is_enabled",
      "view.light_scales.sun",
      "view.sun_shafts.steps",
      "view.hemi_strength"
    ]
    .into_iter()
    .all(|path| find_field(path).is_some_and(|field| field.is_tuning)),
    "the look's and the weather's tunables, described and marked"
  );
  assert!(find_field("view.sun_tint").is_some_and(|field| !field.is_tuning));
}

#[test]
fn lists_its_settings_typed_in_declared_order_a_choice_labelled_in_console_words_the_gpus_as_supplied() {
  let store: GameSettingsStore = GameSettingsStore::new(GameLoadedSettings::default(), Vec::new());
  let adapter: DevtoolsSettingChoice = DevtoolsSettingChoice {
    word: String::from("10de:2684"),
    label: String::from("NVIDIA GeForce RTX 4090 (10de:2684)"),
  };
  let listed: Vec<DevtoolsSetting> =
    GamePanelSettings::list(&store, &[GameSettingsGroup::View, GameSettingsGroup::Render], |list| {
      if list == "gpus" {
        vec![adapter.clone()]
      } else {
        Vec::new()
      }
    });
  let find = |path: &str| {
    listed
      .iter()
      .find(|setting| setting.path == path)
      .unwrap_or_else(|| panic!("{path} listed"))
  };
  let paths: Vec<&str> = listed.iter().map(|setting| setting.path.as_str()).collect();

  assert!(
    paths
      .iter()
      .rposition(|path| path.starts_with("render."))
      .is_some_and(|last| paths[last + 1..].iter().all(|path| path.starts_with("view."))),
    "each group whole, in the settings' declared order rather than the order asked: {paths:?}"
  );
  assert!(
    !paths.windows(2).all(|pair| pair[0] < pair[1]),
    "declared, not path order"
  );
  assert!(find("view.display_transform").choices.contains(&DevtoolsSettingChoice {
    word: String::from("pbrNeutral"),
    label: String::from("pbr_neutral"),
  }));
  assert_eq!(find("render.gpu").choices, [adapter]);
  assert_eq!(find("render.gpu").value, None, "unset, the backend picks");
  assert!(find("render.texture_lod").choices.is_empty());
}

#[test]
fn lists_what_each_setting_resets_to_from_the_stores_preset() {
  let mut store: GameSettingsStore = GameSettingsStore::new(GameLoadedSettings::from(GamePreset::Ultra), Vec::new());

  store.set("view.shadows.sway_cascades", "1").expect("set");
  store.set("render.frame_rate.limit", "60").expect("set");

  let listed: Vec<DevtoolsSetting> =
    GamePanelSettings::list(&store, &[GameSettingsGroup::View, GameSettingsGroup::Render], |_| {
      Vec::new()
    });
  let changed: Vec<&DevtoolsSetting> = listed
    .iter()
    .filter(|setting| setting.value != setting.reference.value)
    .collect();

  assert_eq!(
    changed
      .iter()
      .map(|setting| setting.path.as_str())
      .collect::<Vec<&str>>(),
    ["render.frame_rate.limit", "view.shadows.sway_cascades"]
  );
  assert_eq!(changed[0].reference.value, None, "the preset sets no limit");
  assert_eq!(
    changed[1].reference.value,
    Some(SettingValue::Whole(i64::from(
      GamePreset::Ultra.get_settings().view.shadows.sway_cascades
    )))
  );
  assert!(listed.iter().all(|setting| setting.reference.label == "Ultra preset"));
}

#[test]
fn writes_a_typed_value_as_the_console_line_in_its_settings_words() {
  let line = |path: &str, value: Option<SettingValue>| GamePanelSettings::create_line(path, value.as_ref());

  assert_eq!(
    line(
      "view.display_transform",
      Some(SettingValue::Choice(String::from("pbrNeutral")))
    ),
    Some(String::from("view.display_transform pbr_neutral"))
  );
  assert_eq!(
    line("render.gpu", Some(SettingValue::Choice(String::from("10de:2684")))),
    Some(String::from("render.gpu 10de:2684"))
  );
  assert_eq!(
    line("view.reflections.reach", Some(SettingValue::Whole(300))),
    Some(String::from("view.reflections.reach 300"))
  );
  assert_eq!(
    line("view.reflections.intensity", Some(SettingValue::Fraction(1.5))),
    Some(String::from("view.reflections.intensity 1.5"))
  );
  assert_eq!(
    line("render.frame_rate.limit", None),
    Some(String::from("render.frame_rate.limit none"))
  );
  assert_eq!(line("render.nothing", Some(SettingValue::Whole(1))), None);
}

#[test]
fn lists_every_setting_of_its_groups() {
  let mut panel: GameGraphicsPanel = GameGraphicsPanel::default();
  let store: GameSettingsStore = GameSettingsStore::new(GameLoadedSettings::default(), Vec::new());
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());

  panel.fill(&lend(&store, &frame_times, None));

  let graphics: &mut DevtoolsGraphics = panel.get_view_mut().get_graphics_mut();
  let left_out: Vec<String> = store
    .get_entries()
    .into_iter()
    .map(|entry| entry.path)
    .filter(|path| {
      ["render.", "view.", "upscaling.", "world."]
        .iter()
        .any(|group| path.starts_with(group))
    })
    .filter(|path| !graphics.get_settings().iter().any(|setting| &setting.path == path))
    .collect();

  assert_eq!(left_out, Vec::<String>::new());
}

#[test]
fn fills_the_processs_commit_and_working_set_as_last_read_and_none_once_a_read_failed() {
  let mut panel: GameGraphicsPanel = GameGraphicsPanel::default();
  let store: GameSettingsStore = GameSettingsStore::new(GameLoadedSettings::default(), Vec::new());
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());

  panel.fill(&GamePanelContext {
    process_memory: Some(GameProcessMemory {
      committed: 1_234,
      working_set: Some(567),
    }),
    ..lend(&store, &frame_times, None)
  });

  assert_eq!(
    panel.get_view_mut().get_graphics_mut().get_process_memory(),
    DevtoolsProcessMemory {
      committed: Some(1_234),
      working_set: Some(567),
    }
  );

  panel.fill(&lend(&store, &frame_times, None));

  assert_eq!(
    panel.get_view_mut().get_graphics_mut().get_process_memory(),
    DevtoolsProcessMemory::default()
  );
}

#[test]
fn fills_the_main_threads_table_from_its_times_with_every_part_listed() {
  let mut panel: GameGraphicsPanel = GameGraphicsPanel::default();
  let store: GameSettingsStore = GameSettingsStore::new(GameLoadedSettings::default(), Vec::new());
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());
  let times: GameMainTimes = GameMainTimes::default();

  panel.fill(&GamePanelContext {
    main_times: &times,
    ..lend(&store, &frame_times, None)
  });

  assert_eq!(
    panel.get_view_mut().get_graphics_mut().get_main(),
    &GameMainTimesText::create_table(&times),
    "the panel's table is the command's"
  );
  assert_eq!(panel.get_view_mut().get_graphics_mut().get_main().get_rows().len(), 10);
}

#[test]
fn lists_the_settings_again_only_once_the_store_changed() {
  let mut panel: GameGraphicsPanel = GameGraphicsPanel::default();
  let mut store: GameSettingsStore = GameSettingsStore::new(GameLoadedSettings::default(), Vec::new());
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());

  panel.fill(&lend(&store, &frame_times, None));
  panel.get_view_mut().get_graphics_mut().set_settings(Vec::new());
  panel.fill(&lend(&store, &frame_times, None));

  assert!(
    panel.get_view_mut().get_graphics_mut().get_settings().is_empty(),
    "unchanged settings are not listed again"
  );

  store.set("render.is_gpu_timed", "true").expect("the setting takes it");
  panel.fill(&lend(&store, &frame_times, None));

  let graphics: &mut DevtoolsGraphics = panel.get_view_mut().get_graphics_mut();

  assert!(graphics.is_gpu_timed());
  assert_eq!(
    find_value(graphics, "render.is_gpu_timed"),
    Some(&SettingValue::Flag(true))
  );
}

#[test]
fn sets_what_the_panel_asks_through_the_console_with_its_refusals() {
  let mut panel: GameGraphicsPanel = GameGraphicsPanel::default();
  let mut store: GameSettingsStore = GameSettingsStore::new(GameLoadedSettings::default(), Vec::new());
  let mut console: GameConsole = console();
  let graphics: &mut DevtoolsGraphics = panel.get_view_mut().get_graphics_mut();

  graphics.ask(DevtoolsGraphicsRequest::GpuTimed { is_timed: true });
  graphics.ask(DevtoolsGraphicsRequest::Setting {
    path: String::from("render.texture_lod"),
    value: Some(SettingValue::Whole(2)),
  });
  graphics.ask(DevtoolsGraphicsRequest::Setting {
    path: String::from("render.texture_lod"),
    value: Some(SettingValue::Choice(String::from("sharp"))),
  });

  let lines: Vec<String> = take_lines(&mut panel);

  assert_eq!(
    lines,
    [
      "render.is_gpu_timed true",
      "render.texture_lod 2",
      "render.texture_lod sharp"
    ]
  );

  let answers: Vec<ConsoleAnswer> = lines
    .iter()
    .map(
      |line| match console.execute(lend_play(&mut store, &mut GameWindowInput::default()), None, line) {
        ConsoleReply::Now(answer) => answer,
        ConsoleReply::Later(_) => panic!("'{line}' answered later"),
      },
    )
    .collect();

  assert!(!answers[0].is_failed && !answers[1].is_failed);
  assert!(answers[2].is_failed, "a value the setting does not take is refused");
  assert!(store.get().render.is_gpu_timed);
  assert_eq!(store.get().render.texture_lod, 2);
  assert!(take_lines(&mut panel).is_empty(), "taken once");
}

#[test]
fn lists_an_optional_setting_unset_as_holding_none_and_unsets_one_the_panel_asks_to() {
  let mut panel: GameGraphicsPanel = GameGraphicsPanel::default();
  let mut store: GameSettingsStore = GameSettingsStore::new(GameLoadedSettings::default(), Vec::new());
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());
  let mut console: GameConsole = console();

  store
    .set("render.frame_rate.limit", "60")
    .expect("the setting takes it");
  store.set("view.antialiasing", "none").expect("the setting takes it");
  panel.fill(&lend(&store, &frame_times, None));

  let graphics: &mut DevtoolsGraphics = panel.get_view_mut().get_graphics_mut();

  assert_eq!(
    find_value(graphics, "render.frame_rate.limit"),
    Some(&SettingValue::Whole(60))
  );
  assert_eq!(
    find_value(graphics, "view.antialiasing"),
    Some(&SettingValue::Choice(String::from("none"))),
    "a variant named none is a value, as its schema says it is always set"
  );

  graphics.ask(DevtoolsGraphicsRequest::Setting {
    path: String::from("render.frame_rate.limit"),
    value: None,
  });

  let lines: Vec<String> = take_lines(&mut panel);

  assert_eq!(lines, ["render.frame_rate.limit none"]);

  let ConsoleReply::Now(answer) =
    console.execute(lend_play(&mut store, &mut GameWindowInput::default()), None, &lines[0])
  else {
    panic!("'{}' answered later", lines[0]);
  };

  assert!(!answer.is_failed, "{answer:?}");
  assert_eq!(store.get().render.frame_rate.limit, None);

  panel.fill(&lend(&store, &frame_times, None));

  let unset: Option<Option<SettingValue>> = panel
    .get_view_mut()
    .get_graphics_mut()
    .get_settings()
    .iter()
    .find(|setting| setting.path == "render.frame_rate.limit")
    .map(|setting| setting.value.clone());

  assert_eq!(unset, Some(None), "listed, holding no value while unset");
}

#[test]
fn carries_a_value_holding_spaces_to_the_setting_whole() {
  let mut panel: GameGraphicsPanel = GameGraphicsPanel::default();
  let mut store: GameSettingsStore = GameSettingsStore::new(GameLoadedSettings::default(), Vec::new());
  let mut console: GameConsole = console();

  panel
    .get_view_mut()
    .get_graphics_mut()
    .ask(DevtoolsGraphicsRequest::Setting {
      path: String::from("input.bindings.forward"),
      value: Some(SettingValue::Choice(String::from("Left Shift"))),
    });

  for line in take_lines(&mut panel) {
    let ConsoleReply::Now(answer) =
      console.execute(lend_play(&mut store, &mut GameWindowInput::default()), None, &line)
    else {
      panic!("'{line}' answered later");
    };

    assert!(!answer.is_failed, "{answer:?}");
  }

  assert_eq!(store.get().input.bindings.forward.as_deref(), Some("Left Shift"));
}
