use xrf_ltx::Ltx;
use xrf_renderer_contract::{RenderAntialiasing, RenderDisplayTransform, RenderFrameRate, RenderViewFeatures};
use xrf_setting_schema::{SettingSchema, SettingWords};

use crate::game_preset::GamePreset;
use crate::game_setting_override::GameSettingOverride;
use crate::game_settings::GameSettings;
use crate::game_settings_load::GameSettingsFile;
use crate::game_window_mode::GameWindowMode;

fn over(path: &str, value: &str) -> GameSettingOverride {
  GameSettingOverride {
    path: path.to_owned(),
    value: value.to_owned(),
    origin: String::from("test"),
  }
}

fn high() -> GameSettings {
  GamePreset::High.get_settings()
}

#[test]
fn starts_the_high_preset_from_the_renderers_defaults() {
  let settings: GameSettings = high();

  assert_eq!(settings.view.antialiasing, RenderAntialiasing::Dlss);
  // What the preset leaves alone stays the renderer's own: the sun's map size among it, which costs far less than at
  // 4096 and looks the same.
  assert_eq!(settings.view.shadows.resolution, 2048);
  assert_eq!(settings.view.bloom, RenderViewFeatures::default().bloom);
  assert_eq!(settings.window.mode, GameWindowMode::Fullscreen);
}

#[test]
fn draws_at_the_most_frames_a_second_a_limit_takes_a_lower_limit_beneath_it() {
  let limited = |limit: &str, is_vsync: &str| {
    let mut settings: GameSettings = high();

    settings.set_entry("render.frame_rate.limit", limit).expect("a limit");
    settings
      .set_entry("render.frame_rate.is_vsync", is_vsync)
      .expect("a vsync");
    settings
  };

  for is_vsync in ["false", "true"] {
    let drawn = |limit: &str| limited(limit, is_vsync).get_render_settings().frame_rate;

    assert_eq!(drawn("none").limit, Some(RenderFrameRate::MOST));
    assert_eq!(drawn("0").limit, Some(RenderFrameRate::MOST));
    assert_eq!(drawn("1000").limit, Some(RenderFrameRate::MOST));
    assert_eq!(drawn("144").limit, Some(144));
    assert_eq!(drawn("none").is_vsync, is_vsync == "true");
  }

  // The settings themselves keep the player's choice, so it is shown and saved as set: no cap stays none, one past
  // the ceiling reads back held.
  assert_eq!(high().render.frame_rate.limit, None);
  assert_eq!(
    limited("1000", "true").render.frame_rate.limit,
    Some(RenderFrameRate::MOST)
  );
}

#[test]
fn draws_at_thirty_frames_a_second_in_the_background_held_to_the_same_ceiling() {
  let background = |limit: &str| {
    let mut settings: GameSettings = high();

    settings
      .set_entry("render.frame_rate.background_limit", limit)
      .expect("a background limit");
    settings.get_render_settings().frame_rate.background_limit
  };

  assert_eq!(high().render.frame_rate.background_limit, Some(30));
  assert_eq!(background("30"), Some(30));
  assert_eq!(background("1000"), Some(RenderFrameRate::MOST));
  assert_eq!(background("none"), None);
}

#[test]
fn changes_a_number_a_flag_and_a_variant_over_the_preset() {
  let settings: GameSettings = high().merge(&[
    over("view.shadows.resolution", "1024"),
    over("view.grass.is_shadowed", "off"),
    over("view.display_transform", "agx"),
    over("view.grass.radius", "120"),
    over("window.mode", "windowed"),
  ]);

  assert_eq!(settings.view.shadows.resolution, 1024);
  assert!(!settings.view.grass.is_shadowed);
  assert_eq!(settings.view.display_transform, RenderDisplayTransform::Agx);
  assert!((settings.view.grass.radius - 120.0).abs() < 1e-6);
  assert_eq!(settings.window.mode, GameWindowMode::Windowed);
}

#[test]
fn sets_how_the_world_bends_the_grass_held_to_its_bounds() {
  let mut settings: GameSettings = high().merge(&[
    over("world.grass.benders", "40"),
    over("world.grass.shot_radius", "3.5"),
    over("view.grass.bending.shot_radius", "1"),
  ]);

  settings.hold_to_bounds();

  assert_eq!(settings.world.grass.benders, 15);
  assert!((settings.world.grass.shot_radius - 3.5).abs() < 1e-6);
}

#[test]
fn replaces_a_list_whole() {
  let settings: GameSettings = high().merge(&[over("view.shadows.cascades", "10, 40")]);

  assert_eq!(settings.view.shadows.cascades.len(), 2);
  assert!((settings.view.shadows.cascades[1] - 40.0).abs() < 1e-6);
}

#[test]
fn leaves_out_what_names_nothing_or_takes_no_such_value_and_keeps_the_rest() {
  let settings: GameSettings = high().merge(&[
    over("view.shadows.no_such_setting", "1"),
    over("view.no_such_group.steps", "1"),
    over("view.shadows", "1"),
    over("view.shadows.resolution", "lots"),
    over("view.antialiasing", "nonsense"),
    over("view.shadows.resolution", "1024"),
  ]);

  assert_eq!(settings.view.antialiasing, RenderAntialiasing::Dlss);
  assert_eq!(settings.view.shadows.resolution, 1024);
}

#[test]
fn reads_a_settings_file_by_dotted_sections_with_its_preset() {
  let ltx: Ltx =
    Ltx::read_from_str("[settings]\npreset = high\n\n[view.shadows.contact]\nsteps = 16\n\n[window]\nwidth = 1280\n")
      .expect("the file reads");
  let file: GameSettingsFile = GameSettings::read_settings_ltx(&ltx, "settings.ltx");

  assert_eq!(file.preset, Some(GamePreset::High));

  let settings: GameSettings = high().merge(&file.overrides);

  assert_eq!(settings.view.shadows.contact.steps, 16);
  assert_eq!(settings.window.width, 1280);
}

#[test]
fn reads_an_argument_as_a_path_and_a_value() {
  assert_eq!(
    GameSettingOverride::parse_argument("view.shadows.resolution = 2048"),
    Some(GameSettingOverride {
      path: String::from("view.shadows.resolution"),
      value: String::from("2048"),
      origin: String::from("--set"),
    })
  );
  assert_eq!(GameSettingOverride::parse_argument("view.shadows.resolution"), None);
  assert_eq!(GameSettingOverride::parse_argument("=2048"), None);
}

#[test]
fn names_a_preset_in_any_case_and_refuses_one_the_game_lacks() {
  assert_eq!("high".parse::<GamePreset>(), Ok(GamePreset::High));
  assert_eq!(" HIGH ".parse::<GamePreset>(), Ok(GamePreset::High));
  assert_eq!("ultra".parse::<GamePreset>(), Ok(GamePreset::Ultra));
  assert!("editing".parse::<GamePreset>().is_err());
}

#[test]
fn sways_ultra_s_tree_shadows_in_every_cascade_twice_as_often_as_high_s_and_changes_nothing_else() {
  let (high, mut ultra): (GameSettings, GameSettings) =
    (GamePreset::High.get_settings(), GamePreset::Ultra.get_settings());

  assert_eq!(
    (high.view.shadows.sway_cascades, ultra.view.shadows.sway_cascades),
    (2, 4)
  );
  assert_eq!(high.view.shadows.sway_rates, [30.0, 30.0, 15.0, 15.0]);
  assert_eq!(ultra.view.shadows.sway_rates, [60.0, 60.0, 30.0, 30.0]);

  ultra.view.shadows.sway_cascades = high.view.shadows.sway_cascades;
  ultra.view.shadows.sway_rates = high.view.shadows.sway_rates.clone();

  assert_eq!(ultra, high);
}

#[test]
fn spells_a_name_as_the_settings_hold_it() {
  assert_eq!(SettingWords::format_camel_case("shadow_radius"), "shadowRadius");
  assert_eq!(SettingWords::format_camel_case("ssa_a"), "ssaA");
  assert_eq!(SettingWords::format_camel_case("isTraced"), "isTraced");
}
