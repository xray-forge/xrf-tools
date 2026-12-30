use std::time::Duration;

use xrf_game_attributes::{AttributeId, AttributeRegistry, AttributeSources, CreatureAttributeChange};
use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_contract::{MovementCapabilities, StaminaActivity, StaminaExertion};
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_serialization::StateHasher;
use xrf_game_world::{Online, Store};

use crate::metabolism::metabolism_config::MetabolismConfig;
use crate::stamina::stamina::Stamina;
use crate::stamina::stamina_config::StaminaConfig;
use crate::stamina::stamina_load::StaminaLoad;
use crate::stamina::stamina_loss::StaminaLoss;
use crate::stamina::worn_power_loss::WornPowerLoss;
use crate::system::vitals::Vitals;
use crate::system::vitals_context::VitalsContext;

fn without_restore() -> StaminaConfig {
  StaminaConfig {
    stand_power: 0.0,
    satiety_restore: 0.0,
    ..StaminaConfig::default()
  }
}

fn unequipped() -> f32 {
  WornPowerLoss::default().get_factor()
}

#[test]
fn takes_about_a_quarter_unequipped_and_more_in_heavier_armour() {
  let light: WornPowerLoss = WornPowerLoss::of([0.1]);
  let heavy: WornPowerLoss = WornPowerLoss::of([0.6, 0.3]);

  // The bias is 0.25, and the mean of three items not worn is counted by the factor 0.5.
  assert!((unequipped() - 0.25).abs() < 1e-4);
  // One item of `power_loss` 0.1 gives (0.1 + 2 EPS) / 3 * 0.5 + 0.25.
  assert!((light.get_factor() - (0.1 / 6.0 + 0.25)).abs() < 1e-4);
  assert!(heavy.get_factor() > light.get_factor());
  assert!((heavy.get_factor() - (0.9 / 6.0 + 0.25)).abs() < 1e-4);
  // A game whose creatures wear more pays for each of them.
  assert!((WornPowerLoss::of([0.3; 4]).get_factor() - (1.2 / 6.0 + 0.25)).abs() < 1e-4);
  assert_eq!(WornPowerLoss::of([1.0; 9]).get_factor(), 1.0);
}

#[test]
fn spends_by_activity_through_the_worn_loss() {
  let config: StaminaConfig = without_restore();
  let spent_by = |activity: StaminaActivity| -> f32 {
    let mut stamina: Stamina = Stamina::default();

    stamina.spend(&config, activity, 100.0, config.satiety_restore);

    1.0 - stamina.get_value()
  };
  let walking: f32 = config.walk_power * 100.0 * unequipped();

  // The cost is `walk_power` 0.0002 a game second times the pace's factor. A quarter of it applies unequipped.
  assert!((walking - 0.005).abs() < 1e-5);
  assert!((spent_by(StaminaActivity::Walking) - walking).abs() < 1e-6);
  assert!((spent_by(StaminaActivity::Running) - walking * config.run_factor).abs() < 1e-6);
  assert!((spent_by(StaminaActivity::Sprinting) - walking * config.sprint_factor).abs() < 1e-6);
  assert!(spent_by(StaminaActivity::Standing).abs() < 1e-6);
}

#[test]
fn heavy_armour_drains_walking_faster() {
  let config: StaminaConfig = without_restore();
  let spent_wearing = |worn: WornPowerLoss| -> f32 {
    let mut stamina: Stamina = Stamina::default();

    stamina.set_load(
      StaminaLoad {
        worn,
        ..StaminaLoad::default()
      },
      &config,
    );
    stamina.spend(&config, StaminaActivity::Running, 100.0, config.satiety_restore);

    1.0 - stamina.get_value()
  };
  let bare: f32 = spent_wearing(WornPowerLoss::default());
  let exoskeleton: f32 = spent_wearing(WornPowerLoss::of([1.0; 3]));

  // With three items of `power_loss` 1, the factor is 0.75, three times that of nothing worn.
  assert!((exoskeleton / bare - 0.75 / unequipped()).abs() < 1e-3);
}

#[test]
fn restores_standing_and_by_satiety_and_never_past_full() {
  let config: StaminaConfig = StaminaConfig::default();
  let mut stamina: Stamina = Stamina::default();

  stamina.set_value(0.5, &config);
  stamina.spend(&config, StaminaActivity::Standing, 10.0, config.satiety_restore);

  // The rates are `stand_power` -0.005 and `satiety_power_v` 0.00325 a game second.
  assert!((stamina.get_value() - (0.5 + 0.0825)).abs() < 1e-5);

  stamina.spend(&config, StaminaActivity::Standing, 1000.0, config.satiety_restore);
  assert!((stamina.get_value() - 1.0).abs() < f32::EPSILON);
}

#[test]
fn a_jump_spends_its_power_through_the_worn_loss() {
  let config: StaminaConfig = StaminaConfig::default();
  let mut stamina: Stamina = Stamina::default();

  stamina.jump(&config);

  assert!((1.0 - stamina.get_value() - 0.018 * unequipped()).abs() < 1e-6);
}

#[test]
fn latches_sprint_and_walk_between_their_thresholds() {
  let config: StaminaConfig = StaminaConfig::default();
  let mut stamina: Stamina = Stamina::default();

  // The value is below `cant_sprint_power_begin`, 0.08.
  stamina.set_value(0.07, &config);
  assert!(!stamina.can_sprint() && !stamina.can_jump());
  assert!(stamina.can_walk());

  // The latch holds between begin and end.
  stamina.set_value(0.09, &config);
  assert!(!stamina.can_sprint());

  // The value is above `cant_sprint_power_end`, 0.10.
  stamina.set_value(0.11, &config);
  assert!(stamina.can_sprint() && stamina.can_jump());

  stamina.set_value(0.001, &config);
  assert!(!stamina.can_walk());
  stamina.set_value(0.005, &config);
  assert!(!stamina.can_walk());
  stamina.set_value(0.008, &config);
  assert!(stamina.can_walk());
}

#[test]
fn digests_its_value_its_latches_and_its_load() {
  let config: StaminaConfig = StaminaConfig::default();
  let base: u64 = StateHasher::hash_of(&Stamina::default());
  let mut spent: Stamina = Stamina::default();
  let mut winded: Stamina = Stamina::default();
  let mut fresh: Stamina = Stamina::default();

  spent.set_value(0.5, &config);
  winded.set_value(0.05, &config);
  winded.set_value(0.09, &config);
  fresh.set_value(0.09, &config);

  assert_ne!(StateHasher::hash_of(&spent), base);
  assert_ne!(StateHasher::hash_of(&carrying(10.0, 0.0)), base);
  assert_ne!(StateHasher::hash_of(&winded), StateHasher::hash_of(&fresh));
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

fn carrying(carried: f32, extra: f32) -> Stamina {
  let mut stamina: Stamina = Stamina::default();

  stamina.set_load(
    StaminaLoad {
      carried,
      max_carry: 50.0,
      extra,
      worn: WornPowerLoss::default(),
    },
    &StaminaConfig::default(),
  );

  stamina
}

#[test]
fn a_load_adds_to_walking_and_more_past_the_carry_limit() {
  let config: StaminaConfig = without_restore();
  let spent_walking = |carried: f32| -> f32 {
    let mut stamina: Stamina = carrying(carried, 0.0);

    stamina.spend(&config, StaminaActivity::Walking, 100.0, config.satiety_restore);

    1.0 - stamina.get_value()
  };

  // Half the limit adds half of `walk_weight_power`. A load of 1.5 times the limit adds 1.5 times it, times
  // `overweight_walk_k`.
  let half: f32 = (config.walk_power + config.walk_weight_power * 0.5) * 100.0 * unequipped();
  let over: f32 =
    (config.walk_power + config.walk_weight_power * 1.5 * config.overweight_walk_factor) * 100.0 * unequipped();

  assert!((spent_walking(25.0) - half).abs() < 1e-5);
  assert!((spent_walking(75.0) - over).abs() < 1e-5);
}

#[test]
fn a_load_adds_to_a_jump() {
  let config: StaminaConfig = StaminaConfig::default();
  let mut stamina: Stamina = carrying(50.0, 0.0);

  stamina.jump(&config);

  assert!((1.0 - stamina.get_value() - (config.jump_power + config.jump_weight_power) * unequipped()).abs() < 1e-6);
}

#[test]
fn stops_the_actor_past_its_walk_weight_and_its_equipments_addition() {
  // `max_walk_weight` is 100 kg, and the outfit adds to the limit.
  assert!(carrying(100.0, 0.0).can_walk());
  assert!(carrying(101.0, 0.0).is_overloaded());
  assert!(!carrying(101.0, 0.0).can_walk());
  assert!(carrying(101.0, 10.0).can_walk());
}

#[test]
fn its_capabilities_follow_each_latch_and_the_load() {
  let config: StaminaConfig = StaminaConfig::default();
  let at = |value: f32| -> MovementCapabilities {
    let mut stamina: Stamina = Stamina::default();

    stamina.set_value(value, &config);

    MovementCapabilities::from(&stamina)
  };
  let free: MovementCapabilities = MovementCapabilities::default();

  // A mover without a stamina row moves as one at rest.
  assert_eq!(MovementCapabilities::from(&Stamina::default()), free);
  // The value is below `limping_power_begin`, 0.18, but stamina does not decide a limp.
  assert_eq!(at(0.15), free);
  // The value is below `cant_sprint_power_begin`, 0.08.
  assert_eq!(
    at(0.05),
    MovementCapabilities {
      can_sprint: false,
      can_jump: false,
      ..free
    }
  );
  // The value is below `cant_walk_power_begin`, 0.0015.
  assert_eq!(
    at(0.001),
    MovementCapabilities {
      can_walk: false,
      can_sprint: false,
      can_jump: false,
      ..free
    }
  );
  // The stamina is full, so only the overload stops the creature.
  assert_eq!(
    MovementCapabilities::from(&carrying(101.0, 0.0)),
    MovementCapabilities {
      can_walk: false,
      ..free
    }
  );
}

#[test]
fn a_step_spends_exertions_then_takes_hits_on_rows_alone() {
  let config: StaminaConfig = without_restore();
  let (actor, other): (ObjectId, ObjectId) = (ObjectId::of_index(1), ObjectId::of_index(2));
  let mut stamina: Store<Stamina, Online> = Store::default();

  stamina.insert(actor, Stamina::default(), 0);
  Vitals::step(VitalsContext {
    config: &config,
    metabolism: &MetabolismConfig::default(),
    sources: AttributeSources::new(&AttributeRegistry::default(), &[]),
    objects: &ObjectRegistry::default(),
    attributes: &mut Store::default(),
    stamina: &mut stamina,
    exertions: &[
      StaminaExertion {
        activity: StaminaActivity::Walking,
        game_seconds: 100.0,
        jumped: true,
        ..StaminaExertion::of_creature(actor)
      },
      StaminaExertion::of_creature(other),
    ],
    losses: &[StaminaLoss {
      creature: actor,
      amount: 0.1,
    }],
    changes: &[],
    game_step: Duration::ZERO,
    tick: 7,
  });

  let spent: f32 = (config.jump_power + config.walk_power * 100.0) * unequipped() + 0.1;
  let row: &Stamina = stamina.get(actor).expect("the actor's row");

  assert!((1.0 - row.get_value() - spent).abs() < 1e-5);
  assert_eq!(stamina.get_changed_tick(actor), Some(7));
  assert!(stamina.get(other).is_none(), "a creature without a row spends nothing");
}

#[test]
fn a_step_takes_instant_changes_to_stamina_alone() {
  let config: StaminaConfig = without_restore();
  let actor: ObjectId = ObjectId::of_index(1);
  let mut stamina: Store<Stamina, Online> = Store::default();
  let change = |attribute: AttributeId, amount: f32| CreatureAttributeChange {
    creature: actor,
    attribute,
    amount,
  };

  stamina.insert(actor, Stamina::default(), 0);
  stamina
    .get_mut(actor, 0)
    .expect("the actor's row")
    .set_value(0.5, &config);
  Vitals::step(VitalsContext {
    config: &config,
    metabolism: &MetabolismConfig::default(),
    sources: AttributeSources::new(&AttributeRegistry::default(), &[]),
    objects: &ObjectRegistry::default(),
    attributes: &mut Store::default(),
    stamina: &mut stamina,
    exertions: &[],
    losses: &[],
    changes: &[change(AttributeId::POWER, 0.2), change(AttributeId::HEALTH, 0.3)],
    game_step: Duration::ZERO,
    tick: 1,
  });

  let row: &Stamina = stamina.get(actor).expect("the actor's row");

  assert!((row.get_value() - 0.7).abs() < 1e-5, "health is health's");
}
