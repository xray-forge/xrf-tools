//! The player's HUD: the wire crosshair from `[hud_cursor]` while a firearm is drawn and not aimed, and the readout of
//! its rounds loaded and carried, fire mode and ammo.

use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_developer::{DeveloperCrosshair, DeveloperHud};
use xrf_math::glam::Vec4;

use crate::hud::game_crosshair_config::GameCrosshairConfig;
use crate::hud::game_hud::GameHud;
use crate::state::game_weapon_frame::GameWeaponFrame;
use crate::tests::fixtures;

fn read(text: &str) -> (GameCrosshairConfig, Vec<String>) {
  let file: ConfigFile = ConfigFile::parse("system.ltx", text).expect("the config reads");
  let mut issues: ConfigIssues = ConfigIssues::default();
  let config: GameCrosshairConfig = GameCrosshairConfig::read(
    &mut file
      .read_section(GameCrosshairConfig::SECTION, &mut issues)
      .expect("[hud_cursor]"),
  );

  (config, issues.iter().map(ToString::to_string).collect())
}

#[test]
fn reads_the_crosshair_and_keeps_anomalys_for_what_does_not_read() {
  let (config, issues): (GameCrosshairConfig, Vec<String>) =
    read("[hud_cursor]\ncross_length = 0.002\nmin_radius = 0.01\nmax_radius = 0.1\ncross_color = 1,0,0,1\n");

  assert_eq!(
    config,
    GameCrosshairConfig {
      length: 0.002,
      min_radius: 0.01,
      max_radius: 0.1,
      color: Vec4::new(1.0, 0.0, 0.0, 1.0),
    }
  );
  assert!(issues.is_empty(), "{issues:?}");

  let (config, issues): (GameCrosshairConfig, Vec<String>) =
    read("[hud_cursor]\ncross_length = 0.002\nmin_radius = 0\nmax_radius = 0\ncross_color = 1,0,0\n");

  assert_eq!(config.color, GameCrosshairConfig::default().color);
  assert_eq!(
    issues,
    vec!["system.ltx [hud_cursor] cross_color: '1,0,0' is not four numbers"]
  );
}

#[test]
fn opens_the_gap_by_its_narrowest_twice_as_x_ray_adds_it_to_the_clamped_dispersion() {
  let gap = |min_radius: f32, max_radius: f32| -> f32 {
    GameCrosshairConfig {
      min_radius,
      max_radius,
      ..GameCrosshairConfig::default()
    }
    .get_radius()
  };

  assert_eq!(gap(0.0, 0.0), 0.0);
  assert_eq!(gap(0.01, 0.1), 0.02);
  // Clamped low first, as X-Ray's clamp: bounds the wrong way round keep the narrowest.
  assert_eq!(gap(0.01, 0.0), 0.02);
}

#[test]
fn shows_the_crosshair_and_the_rounds_fire_mode_and_ammo_of_the_drawn_firearm() {
  let config: GameCrosshairConfig = GameCrosshairConfig::default();

  assert_eq!(
    GameHud::create(Some(&fixtures::drawn_rifle(Some(-1))), &config),
    Some(DeveloperHud {
      crosshair: Some(DeveloperCrosshair {
        radius: 0.0,
        length: 0.001,
        color: [179, 179, 179, 128],
      }),
      readout: vec![String::from("27/90 A"), String::from("ammo_5.45x39_fmj")],
    })
  );
  assert_eq!(
    GameHud::create(Some(&fixtures::drawn_rifle(Some(3))), &config).map(|hud| hud.readout),
    Some(vec![String::from("27/90 3"), String::from("ammo_5.45x39_fmj")])
  );
  assert_eq!(
    GameHud::create(Some(&fixtures::drawn_rifle(None)), &config).map(|hud| hud.readout),
    Some(vec![String::from("27/90"), String::from("ammo_5.45x39_fmj")])
  );
}

#[test]
fn hides_the_crosshair_down_the_sights_and_shows_nothing_with_no_firearm_drawn() {
  let config: GameCrosshairConfig = GameCrosshairConfig::default();
  let mut aimed: GameWeaponFrame = fixtures::drawn_rifle(None);

  aimed.hand.is_zoomed = true;

  assert_eq!(
    GameHud::create(Some(&aimed), &config).map(|hud| hud.crosshair),
    Some(None)
  );
  assert_eq!(GameHud::create(None, &config), None);
}
