use crate::locomotion::creature_locomotion_definition::CreatureLocomotionDefinition;
use crate::locomotion::locomotion_settings::LocomotionSettings;

const DOG: CreatureLocomotionDefinition = CreatureLocomotionDefinition {
  walk_speed: 1.45,
  run_speed: Some(6.5),
  acceleration: 2.5,
  turn_rate: 2.5,
};

#[test]
fn runs_as_it_walks_without_a_running_speed_and_is_a_mans_width_without_a_body() {
  let settings: LocomotionSettings =
    LocomotionSettings::new(&CreatureLocomotionDefinition { run_speed: None, ..DOG }, None);

  assert_eq!([settings.max_walk_speed, settings.max_run_speed], [1.45, 1.45]);
  assert_eq!(settings.radius, LocomotionSettings::DEFAULT_RADIUS);
  assert_eq!(LocomotionSettings::new(&DOG, Some(0.3)).radius, 0.3);
}

#[test]
fn runs_at_a_speed_nearer_its_run_than_its_walk() {
  let dog: LocomotionSettings = LocomotionSettings::new(&DOG, None);

  assert!(!dog.is_running(1.5) && !dog.is_running(3.9));
  assert!(dog.is_running(4.1) && dog.is_running(6.5));
}
