//! Report of a run's context, as the About panel and a crash report show it.

use std::path::PathBuf;

use xrf_env_flags::{EnvFlagKind, EnvFlagReading};
use xrf_game_server::GameFlowStage;
use xrf_game_settings::{GamePreset, GameSettingEntry};
use xrf_game_state::fixtures::difficulty_fixtures::choose_presets;
use xrf_renderer_contract::{RenderBackend, RenderDeviceReport, RenderDlssAvailability};

use crate::fixtures::fixture_run::create_run_info;
use crate::run::game_run_context::GameRunContext;
use crate::run::game_run_game::GameRunGame;
use crate::run::game_run_info::GameRunInfo;
use crate::run::game_run_report::GameRunReport;
use crate::run::game_run_settings::GameRunSettings;

fn list_rows(report: &GameRunReport, title: &str) -> Vec<String> {
  report
    .sections
    .iter()
    .filter(|section| section.title == title)
    .flat_map(|section| &section.rows)
    .map(|row| format!("{}: {}", row.label, row.value))
    .collect()
}

#[test]
fn tells_what_the_run_is_before_it_plays_leaving_out_what_is_not_known() {
  let report: GameRunReport = GameRunContext::new(create_run_info()).create_report();

  assert_eq!(
    report.sections.iter().map(|section| section.title).collect::<Vec<_>>(),
    ["Build", "Machine", "Launch", "Cache", "Paths", "Environment"]
  );
  assert_eq!(
    list_rows(&report, "Build"),
    [
      "Version: 0.1.0 (local)",
      "Commit: 1c84ad2 on main, with uncommitted changes",
      "CI run: 20412",
      "Profile: release"
    ]
  );
  assert_eq!(
    list_rows(&report, "Launch")[..3],
    [
      "Command line: \"C:\\Games\\X R F\\xrf-game.exe\" --seed 7",
      "Development commands: allowed",
      "Process: 4242"
    ]
  );
  assert_eq!(list_rows(&report, "Cache"), ["Directory: none"]);
  assert_eq!(list_rows(&report, "Paths"), ["Log: none written"]);
  assert_eq!(list_rows(&report, "Environment"), ["Variables: none set"]);
  assert!(report.to_string().starts_with("Build\n  Version: 0.1.0 (local)\n"));
  assert!(report.to_string().contains("\n\nMachine\n  System: "));
}

#[test]
fn tells_where_the_game_last_stood_and_the_settings_unlike_the_presets() {
  let context: GameRunContext = GameRunContext::new(create_run_info());

  context.update(|state| {
    state.flow = Some(GameFlowStage::Playing);
    state.game = Some(GameRunGame {
      level: String::from("zaton"),
      seed: 7,
      rules: Some(choose_presets(&[("gameplay", "veteran"), ("my_mod.survival", "hard")])),
      tick: Some(266),
      record: Some(PathBuf::from("walk.jsonl")),
      replay: None,
    });
    state.device = Some(RenderDeviceReport {
      backend: RenderBackend::Vulkan,
      adapter: String::from("Test GPU"),
      driver: Some(String::from("NVIDIA 617.14")),
      has_ray_queries: true,
      dlss: RenderDlssAvailability::Unbuilt,
      ray_reconstruction: RenderDlssAvailability::Unbuilt,
    });
    state.settings = Some(GameRunSettings {
      preset: GamePreset::High,
      changed: vec![GameSettingEntry {
        path: String::from("view.shadows.resolution"),
        value: String::from("1024"),
      }],
    });
  });

  let report: GameRunReport = context.create_report();

  assert_eq!(
    list_rows(&report, "Game"),
    [
      "State: playing",
      "Level: zaton",
      "Seed: 7",
      "Difficulties: gameplay = veteran, my_mod.survival = hard",
      "Tick: 266",
      "Recording: walk.jsonl"
    ]
  );
  assert_eq!(
    list_rows(&report, "Machine")[3..],
    ["GPU: Test GPU", "Driver: NVIDIA 617.14", "Graphics API: Vulkan"]
  );
  assert_eq!(
    list_rows(&report, "Settings"),
    ["Preset: high", "view.shadows.resolution: 1024"]
  );
}

#[test]
fn tells_whether_loads_use_the_caches_and_where_those_are() {
  let mut info: GameRunInfo = create_run_info();

  info.paths.cache = Some(PathBuf::from("cache"));

  let context: GameRunContext = GameRunContext::new(info);

  context.note_caching(false);
  assert_eq!(
    list_rows(&context.create_report(), "Cache"),
    ["State: off", "Directory: cache"]
  );

  context.note_caching(true);
  assert_eq!(
    list_rows(&context.create_report(), "Cache"),
    ["State: on", "Directory: cache"]
  );
}

#[test]
fn reports_at_once_while_another_holds_the_state() {
  let context: GameRunContext = GameRunContext::new(create_run_info());
  let mut report: Option<GameRunReport> = None;

  context.update(|_| report = Some(context.create_report()));

  assert_eq!(
    list_rows(&report.expect("a report"), "Game"),
    ["State: not read, since it was being updated just then"]
  );
}

#[test]
fn marks_a_variable_whose_value_the_game_does_not_take() {
  let context: GameRunContext = GameRunContext::new(GameRunInfo {
    environment: vec![EnvFlagReading {
      name: "XRF_RENDER_BACKEND",
      kind: EnvFlagKind::Runtime,
      description: "",
      default: "the platform's",
      value: Some(String::from("glide")),
      applied: None,
    }],
    ..create_run_info()
  });

  assert_eq!(
    list_rows(&context.create_report(), "Environment"),
    ["XRF_RENDER_BACKEND: glide (not valid, the default applies: the platform's)"]
  );
}
