use std::f32::consts::PI;

use xrf_game_config::{ConfigIssue, ConfigIssues};

use crate::locomotion::locomotion_config::LocomotionConfig;
use crate::locomotion::locomotion_settings::LocomotionSettings;
use crate::tests::fixtures::read_config;

#[test]
fn reads_a_stalkers_speeds_through_its_movement_speeds_section_and_a_monsters_from_its_velocities() {
  let (config, _): (LocomotionConfig, ConfigIssues) = read_config();

  assert_eq!(
    config.get("stalker"),
    Some(&LocomotionSettings {
      max_walk_speed: 1.1,
      max_run_speed: 3.0,
      acceleration: LocomotionConfig::DEFAULT_ACCELERATION,
      rotation_rate: PI,
      radius: LocomotionConfig::DEFAULT_RADIUS,
    })
  );
  assert_eq!(
    config.get("dog"),
    Some(&LocomotionSettings {
      max_walk_speed: 1.45,
      max_run_speed: 6.5,
      acceleration: 2.5,
      rotation_rate: 2.5,
      radius: 0.3,
    })
  );
  // The speeds section and the knife name no creature of their own.
  assert_eq!(config.get("stalker_speeds"), None);
  assert_eq!(config.get("wpn_knife"), None);
  assert_eq!(config.len(), 3);
}

#[test]
fn runs_at_a_speed_nearer_its_run_than_its_walk() {
  let (config, _): (LocomotionConfig, ConfigIssues) = read_config();
  let dog: &LocomotionSettings = config.get("dog").expect("the dog");

  assert!(!dog.is_running(1.5) && !dog.is_running(3.9));
  assert!(dog.is_running(4.1) && dog.is_running(6.5));
}

#[test]
fn gives_no_settings_to_a_section_whose_walking_speed_does_not_read_saying_why() {
  let (config, issues): (LocomotionConfig, ConfigIssues) = read_config();
  let lines: Vec<String> = issues.iter().map(ConfigIssue::to_string).collect();

  assert_eq!(config.get("ghost"), None);
  assert_eq!(config.get("snork"), None);
  assert_eq!(
    lines,
    [
      "system.ltx [missing_speeds]: is missing",
      "system.ltx [snork] Velocity_WalkFwdNormal: 'fast' is no number",
    ]
  );
}
