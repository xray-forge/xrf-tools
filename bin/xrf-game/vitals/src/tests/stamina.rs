use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_objects::StateHasher;

use crate::stamina::stamina::Stamina;
use crate::stamina::stamina_activity::StaminaActivity;
use crate::stamina::stamina_config::StaminaConfig;
use crate::stamina::stamina_load::StaminaLoad;

/// Creates stamina that only walking spends: no restore while moving, none standing.
fn without_restore() -> Stamina {
  Stamina::new(StaminaConfig {
    stand_power: 0.0,
    satiety_restore: 0.0,
    ..StaminaConfig::default()
  })
}

#[test]
fn spends_by_activity_through_the_unequipped_loss() {
  let config: StaminaConfig = StaminaConfig::default();
  let spent_by = |activity: StaminaActivity| -> f32 {
    let mut stamina: Stamina = without_restore();

    stamina.spend(activity, 100.0);

    1.0 - stamina.get_value()
  };

  // walk_power 0.0002 a game second, a quarter of it taken unequipped, times the pace's factor.
  assert!((spent_by(StaminaActivity::Walking) - 0.005).abs() < 1e-6);
  assert!((spent_by(StaminaActivity::Running) - 0.005 * config.run_factor).abs() < 1e-6);
  assert!((spent_by(StaminaActivity::Sprinting) - 0.005 * config.sprint_factor).abs() < 1e-6);
  assert!(spent_by(StaminaActivity::Standing).abs() < 1e-6);
}

#[test]
fn restores_standing_and_by_satiety_and_never_past_full() {
  let mut stamina: Stamina = Stamina::default();

  stamina.set_value(0.5);
  stamina.spend(StaminaActivity::Standing, 10.0);

  // stand_power -0.005 and satiety_power_v 0.00325 a game second.
  assert!((stamina.get_value() - (0.5 + 0.0825)).abs() < 1e-5);

  stamina.spend(StaminaActivity::Standing, 1000.0);
  assert!((stamina.get_value() - 1.0).abs() < f32::EPSILON);
}

#[test]
fn a_jump_spends_its_power_through_the_unequipped_loss() {
  let mut stamina: Stamina = Stamina::default();

  stamina.jump();

  assert!((1.0 - stamina.get_value() - 0.018 * 0.25).abs() < 1e-6);
}

#[test]
fn latches_sprint_walk_and_run_between_their_thresholds() {
  let mut stamina: Stamina = Stamina::default();

  // Under cant_sprint_power_begin 0.08: neither a sprint nor a jump.
  stamina.set_value(0.07);
  assert!(!stamina.can_sprint() && !stamina.can_jump());
  assert!(!stamina.can_run(), "under limping_power_begin too");
  assert!(stamina.can_walk());

  // Between begin and end the latch holds.
  stamina.set_value(0.09);
  assert!(!stamina.can_sprint());

  // Over cant_sprint_power_end 0.10 it lets go; limping holds until over 0.29.
  stamina.set_value(0.11);
  assert!(stamina.can_sprint() && stamina.can_jump());
  assert!(!stamina.can_run());

  stamina.set_value(0.3);
  assert!(stamina.can_run());

  stamina.set_value(0.001);
  assert!(!stamina.can_walk());
  stamina.set_value(0.005);
  assert!(!stamina.can_walk());
  stamina.set_value(0.008);
  assert!(stamina.can_walk());
}

#[test]
fn digests_its_value_its_latches_and_its_settings() {
  let base: u64 = StateHasher::hash_of(&Stamina::default());
  let mut spent: Stamina = Stamina::default();
  let mut winded: Stamina = Stamina::default();

  spent.set_value(0.5);
  winded.set_value(0.05);
  winded.set_value(0.09);

  assert_ne!(StateHasher::hash_of(&spent), base);
  assert_ne!(
    StateHasher::hash_of(&carrying(10.0, 0.0)),
    StateHasher::hash_of(&without_restore())
  );
  assert_ne!(
    StateHasher::hash_of(&winded),
    StateHasher::hash_of(&{
      let mut fresh: Stamina = Stamina::default();
      fresh.set_value(0.09);
      fresh
    })
  );
  assert_ne!(
    StateHasher::hash_of(&Stamina::new(StaminaConfig {
      jump_power: 0.5,
      ..StaminaConfig::default()
    })),
    base
  );
}

#[test]
fn reads_the_trees_condition_section() {
  let file: ConfigFile = ConfigFile::parse(
    "actor.ltx",
    "[actor_condition]\nwalk_power = 0.00002\nstand_power = -0.001\njump_power = 0.01\naccel_k = 3\nsprint_k = 100\n\
     satiety_power_v = 0.005\ncant_sprint_power_begin = 0.10\ncant_sprint_power_end = 0.30\n\
     cant_walk_power_begin = 0.01\ncant_walk_power_end = 0.10\nlimping_power_begin = 0.1\nlimping_power_end = 0.2\n\
     walk_weight_power = 0.00004\njump_weight_power = 0.01\noverweight_walk_k = 10\noverweight_jump_k = 10\n\
     max_walk_weight = 60\n",
  )
  .expect("Call of Pripyat's [actor_condition]");
  let mut issues: ConfigIssues = ConfigIssues::default();
  let config: StaminaConfig = StaminaConfig::read(
    &mut file
      .read_section("actor_condition", &mut issues)
      .expect("[actor_condition]"),
  );

  assert!(issues.is_empty(), "{issues:?}");
  assert!((config.sprint_factor - 100.0).abs() < f32::EPSILON);
  assert!((config.sprint_end - 0.30).abs() < f32::EPSILON);
  assert!((config.stand_power + 0.001).abs() < f32::EPSILON);
  assert!((config.max_walk_weight - 60.0).abs() < f32::EPSILON);
  assert!((config.overweight_jump_factor - 10.0).abs() < f32::EPSILON);
}

/// Creates stamina carrying `carried` of a 50 kg limit, its outfit adding `extra`.
fn carrying(carried: f32, extra: f32) -> Stamina {
  let mut stamina: Stamina = without_restore();

  stamina.set_load(StaminaLoad {
    carried,
    max_carry: 50.0,
    extra,
  });

  stamina
}

#[test]
fn a_load_adds_to_walking_and_more_past_the_carry_limit() {
  let config: StaminaConfig = StaminaConfig::default();
  let spent_walking = |carried: f32| -> f32 {
    let mut stamina: Stamina = carrying(carried, 0.0);

    stamina.spend(StaminaActivity::Walking, 100.0);

    1.0 - stamina.get_value()
  };

  // Half the limit adds half walk_weight_power; 1.5 times it adds 1.5 times it by overweight_walk_k.
  let half: f32 = (config.walk_power + config.walk_weight_power * 0.5) * 100.0 * 0.25;
  let over: f32 = (config.walk_power + config.walk_weight_power * 1.5 * config.overweight_walk_factor) * 100.0 * 0.25;

  assert!((spent_walking(25.0) - half).abs() < 1e-5);
  assert!((spent_walking(75.0) - over).abs() < 1e-5);
}

#[test]
fn a_load_adds_to_a_jump() {
  let config: StaminaConfig = StaminaConfig::default();
  let mut stamina: Stamina = carrying(50.0, 0.0);

  stamina.jump();

  assert!((1.0 - stamina.get_value() - (config.jump_power + config.jump_weight_power) * 0.25).abs() < 1e-6);
}

#[test]
fn stops_the_actor_past_its_walk_weight_and_its_equipments_addition() {
  // max_walk_weight 100: 100 kg still walks, 101 kg does not, unless the outfit adds to the limit.
  assert!(carrying(100.0, 0.0).can_walk());
  assert!(carrying(101.0, 0.0).is_overloaded());
  assert!(!carrying(101.0, 0.0).can_walk());
  assert!(carrying(101.0, 10.0).can_walk());
}
