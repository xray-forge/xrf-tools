use xrf_renderer_contract::{RenderGrassBender, RenderViewOptions};
use xrf_setting_schema::{SettingField, SettingKind, SettingNumber, SettingSchema, SettingWords};

use crate::game_preset::GamePreset;
use crate::game_settings::GameSettings;

fn list_words(path: &str) -> Vec<String> {
  match GameSettings::describe_setting(path).map(|field| field.kind) {
    Some(SettingKind::Choice { values }) => values.into_iter().map(|choice| choice.value).collect(),
    other => panic!("{path} is a choice, not {other:?}"),
  }
}

#[test]
fn holds_the_view_and_its_upscaling_as_the_renderer_holds_its_view_options() {
  let mut settings: GameSettings = GamePreset::High.get_settings();

  settings.view.shadows.resolution = 1;
  settings.view.grass.radius = 1000.0;
  settings.upscaling.sharpening = 9.0;
  settings.window.width = 1;
  settings.audio.volumes.music = 2.0;

  let mut options: RenderViewOptions = settings.get_view_options();

  options.hold_to_bounds();
  settings.hold_to_bounds();

  assert_eq!(
    (&settings.view, settings.upscaling),
    (&options.features, options.output.upscaling)
  );
  assert_eq!(settings.window.width, 640, "the window's size held too");
  assert_eq!(settings.audio.volumes.music, 1.0);
}

#[test]
fn describes_a_setting_as_the_renderer_does_its_choices_spelled_as_the_console_writes_them() {
  let kind = |path: &str| GameSettings::describe_setting(path).map(|field| field.kind);
  let Some(SettingKind::Number(cascades)) = kind("view.shadows.sway_cascades") else {
    panic!("the swaying cascades are a number");
  };

  assert_eq!((cascades.min, cascades.max), (0.0, 4.0));
  assert!(cascades.is_integer);
  assert_eq!(kind("view.grass.is_shadowed"), Some(SettingKind::Flag));
  assert_eq!(
    list_words("view.display_transform"),
    ["extended_reinhard", "agx", "pbr_neutral"]
  );
  assert_eq!(list_words("render.texture_quality"), ["low", "medium", "high", "full"]);
  assert_eq!(list_words("render.backend"), ["d3d12", "vulkan", "metal"]);
  assert_eq!(
    GameSettings::describe_setting("render.backend").and_then(|field| field.none),
    Some(String::from("the first that starts")),
    "an optional choice keeps what none means"
  );
}

#[test]
fn describes_the_game_own_groups_as_their_settings_types_do() {
  let kind = |path: &str| GameSettings::describe_setting(path).map(|field| field.kind);
  let number = |path: &str| match kind(path) {
    Some(SettingKind::Number(number)) => number,
    other => panic!("{path} is a number, not {other:?}"),
  };
  let benders: SettingNumber = number("world.grass.benders");

  assert_eq!(
    (benders.min, benders.max, benders.is_integer),
    (1.0, RenderGrassBender::LIMIT as f32, true)
  );
  assert_eq!(
    (number("audio.background").min, number("audio.background").max),
    (0.0, 1.0)
  );
  assert_eq!(number("audio.volumes.music").max, 1.0);
  assert_eq!(number("input.sensitivity").max, 0.1);
  assert_eq!(kind("input.lookout_toggle"), Some(SettingKind::Flag));
  assert_eq!(list_words("window.mode"), ["windowed", "fullscreen"]);
}

#[test]
fn describes_every_setting_the_paths_list_its_value_one_it_takes() {
  for entry in GamePreset::High.get_settings().get_entries() {
    let field: SettingField = GameSettings::describe_setting(&entry.path).expect("described");
    let is_unset: bool = entry.value == SettingWords::UNSET && field.none.is_some();

    match field.kind {
      SettingKind::Flag => assert!(matches!(entry.value.as_str(), "true" | "false"), "{}", entry.path),
      SettingKind::Choice { values } => assert!(
        values.iter().any(|choice| choice.value == entry.value) || is_unset,
        "{} = {}",
        entry.path,
        entry.value
      ),
      _ => {}
    }
  }
}

#[test]
fn describes_no_group_or_unknown_path_as_one_setting() {
  for path in ["view.grass", "render.unknown", "input.bindings", "audio.volumes", ""] {
    assert_eq!(GameSettings::describe_setting(path), None, "{path}");
  }
}
