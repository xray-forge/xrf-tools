//! Combat through the whole tick: attacks, damage, ammo boxes, recoil and the order of events.

use std::sync::Arc;
use std::time::Duration;

use xrf_collections::BTreeMap;
use xrf_game_attributes::{AttributeModifierDefinition, AttributeName, AttributeRegistry, ModifierOperation};
use xrf_game_ballistics::{Bullet, BulletHit};
use xrf_game_behaviour::AttackOrder;
use xrf_game_contract::{Hit, ItemType, MovementAction, Shot, ShotAim, SoundKind, ViewState, WeaponCommand};
use xrf_game_health::CreatureDeath;
use xrf_game_inventory::{InventoryCommand, ItemDefinition, ItemDefinitions, ItemGear};
use xrf_game_loop::LoopModelRead;
use xrf_game_objects::{EntityName, ObjectCreature, ObjectId, ObjectRegistry};
use xrf_game_serialization::StateReadNote;
use xrf_game_sound::{MaterialSoundSet, MaterialSoundTable};
use xrf_game_weapons::{WeaponAttack, WeaponAttribute, WeaponConfigKey, WeaponEventKind, Weapons};
use xrf_math::glam::Vec3;

use crate::difficulty::difficulty_command::DifficultyCommand;
use crate::fixtures::combat_fixtures::{
  RIFLE_DEFINITIONS, add_shooter, add_shooter_at, arm, armed_state, armed_walking_state, attack, read_weapon_configs,
};
use crate::fixtures::definition_fixtures::DAMAGE_TYPES;
use crate::fixtures::difficulty_fixtures::{DIFFICULTIES, with_difficulties};
use crate::fixtures::fixture_states::{
  PRIMARY_SLOT, control_command, create_item, edit_inventory, player_control, player_id, press, static_data_mut,
  world_command,
};
use crate::fixtures::sync_test_stepper::SyncTestStepper;
use crate::model::weapon::game_weapon_model::GameWeaponModel;
use crate::model::weapon::game_weapon_model_read::GameWeaponModelRead;
use crate::state::digest::game_state_digest::GameStateDigest;
use crate::state::game_attack_command::GameAttackCommand;
use crate::state::game_command::GameCommand;
use crate::state::game_control::GameControl;
use crate::state::game_control_command::GameControlCommand;
use crate::state::game_event::GameEvent;
use crate::state::game_hand_frame::GameHandFrame;
use crate::state::game_saved::GameSaved;
use crate::state::game_state::GameState;
use crate::state::game_world_command::GameWorldCommand;

#[test]
fn a_stalker_told_to_attack_shoots_the_player_and_takes_its_health() {
  let (mut stepper, stalker): (SyncTestStepper, ObjectId) = SyncTestStepper::new_with(|| {
    let mut game: GameState = armed_state();
    let stalker: ObjectId = add_shooter(&mut game);

    arm(&mut game, (stalker, 30));

    (game, stalker)
  });
  let events: Vec<GameEvent> = attack(&mut stepper, stalker);
  let shots: usize = events
    .iter()
    .filter(|event| matches!(event, GameEvent::Shot(shot) if shot.shooter == stalker))
    .count();
  let damages: Vec<f32> = events
    .iter()
    .filter_map(|event| match event {
      GameEvent::Damage(damage) if damage.hit.target == player_id() && damage.hit.owner == stalker => {
        Some(damage.harm.lost)
      }
      _ => None,
    })
    .collect();
  let deaths: Vec<CreatureDeath> = events
    .iter()
    .filter_map(|event| match event {
      GameEvent::Death(death) => Some(*death),
      _ => None,
    })
    .collect();
  let health: f32 = stepper
    .get_state()
    .world
    .objects
    .get_creatures()
    .get(player_id())
    .expect("the player's health")
    .health;

  // Each hit takes 0.6 of the player's health, so the second kills it and the stalker stops.
  assert_eq!(shots, 2, "a shot each pull until the player dies");
  assert_eq!(damages.len(), 2, "each bullet meets the player's body");
  assert!(health <= 0.0, "the player's health is gone: {health}");
  assert_eq!(
    deaths
      .iter()
      .map(|death| (death.creature, death.killer))
      .collect::<Vec<_>>(),
    [(player_id(), Some(stalker))],
    "the player dies once, killed by the stalker"
  );
  assert!(deaths[0].weapon.is_some(), "by the stalker's rifle");
}

#[test]
fn a_stalker_told_to_attack_takes_its_most_expensive_firearm_in_hand_and_another_when_it_loses_that() {
  const PRICED: &str = "wpn_priced";
  const BINOCULARS: &str = "wpn_binoc";
  let (mut stepper, (stalker, priced)) = SyncTestStepper::new_with(|| {
    let mut game: GameState = armed_state();
    let stalker: ObjectId = add_shooter(&mut game);
    let mut items: BTreeMap<EntityName, ItemDefinition> = game
      .static_data
      .items
      .iter()
      .map(|(entity, item)| (entity.clone(), item.clone()))
      .collect();
    let rifle: ItemDefinition = items[&EntityName::new("wpn_ak74")].clone();

    items.insert(
      EntityName::new(BINOCULARS),
      ItemDefinition {
        cost: 200,
        r#type: ItemType::Binoculars,
        ..rifle.clone()
      },
    );
    items.insert(EntityName::new(PRICED), ItemDefinition { cost: 100, ..rifle });
    static_data_mut(&mut game).items = Arc::new(ItemDefinitions::new(items, &AttributeRegistry::default()));

    let (mut inventory, objects) = edit_inventory(&mut game);

    for entity in [BINOCULARS, "wpn_ak74"] {
      inventory
        .give(objects, stalker, &EntityName::new(entity))
        .expect("given");
    }

    let priced: ObjectId = inventory
      .give(objects, stalker, &EntityName::new(PRICED))
      .expect("the one that costs more");

    (game, (stalker, priced))
  });
  let get_held = |stepper: &SyncTestStepper| {
    let game: &GameState = stepper.get_state();

    game
      .get_inventory()
      .get_active_item(&game.world.objects, stalker)
      .and_then(|item| Some(game.world.objects.get_records().get(item)?.entity.clone()))
  };

  assert_eq!(get_held(&stepper), None);
  attack(&mut stepper, stalker);
  assert_eq!(get_held(&stepper), Some(EntityName::new(PRICED)));

  stepper.step([control_command(GameControlCommand {
    creature: stalker.get_raw(),
    control: GameControl::Inventory(InventoryCommand::Drop { item: priced.get_raw() }),
  })]);
  assert_eq!(get_held(&stepper), None);
  attack(&mut stepper, stalker);
  assert_eq!(get_held(&stepper), Some(EntityName::new("wpn_ak74")));
}

/// Has a stalker shoot the player of a game at `preset` of a difficulty, and returns the health each hit took and the
/// health left.
fn shoot_player_at(preset: &str) -> (Vec<f32>, f32) {
  const DEFINITIONS: &str = "[difficulty.a]\ndefault = whole\npresets.whole.damage_taken = 1\n\
     presets.half = { damage_taken = 0.5, immunities.bullet = 0.5 }\n\
     presets.lucky = { killing_hit_threshold = 0.2, last_chance_health = 0.1, invulnerable_time = 60 }\n";
  let (mut stepper, stalker): (SyncTestStepper, ObjectId) = SyncTestStepper::new_with(|| {
    let mut game: GameState = with_difficulties(armed_state(), &format!("{DAMAGE_TYPES}{DEFINITIONS}"));
    let stalker: ObjectId = add_shooter(&mut game);

    arm(&mut game, (stalker, 30));

    (game, stalker)
  });

  stepper.step([world_command(GameWorldCommand::ChangeDifficulty(
    DifficultyCommand::SetPreset {
      difficulty: String::from("a"),
      preset: String::from(preset),
    },
  ))]);

  let lost: Vec<f32> = attack(&mut stepper, stalker)
    .iter()
    .filter_map(|event| match event {
      GameEvent::Damage(damage) if damage.hit.target == player_id() => Some(damage.harm.lost),
      _ => None,
    })
    .collect();
  let objects = &stepper.get_state().world.objects;

  (
    lost,
    objects.get_creatures().get(player_id()).expect("the player").health,
  )
}

#[test]
fn a_difficulty_scales_the_hits_on_the_player_and_gives_it_a_last_chance() {
  let (whole, dead): (Vec<f32>, f32) = shoot_player_at("whole");
  let (half, _): (Vec<f32>, f32) = shoot_player_at("half");
  let (lucky, left): (Vec<f32>, f32) = shoot_player_at("lucky");

  assert!(dead <= 0.0, "{dead}");
  assert!((half[0] - whole[0] * 0.25).abs() < 1e-6, "{half:?} of {whole:?}");
  assert_eq!(lucky[0], whole[0], "a last chance weakens no hit");
  assert_eq!(left, 0.1, "the second hit would have killed: {lucky:?}");
}

#[test]
fn a_stalker_whose_magazine_is_empty_reloads_from_what_it_carries_before_it_fires() {
  let (mut stepper, stalker): (SyncTestStepper, ObjectId) = SyncTestStepper::new_with(|| {
    let mut game: GameState = armed_state();
    let stalker: ObjectId = add_shooter(&mut game);

    arm(&mut game, (stalker, 0));
    let (mut inventory, objects) = edit_inventory(&mut game);

    inventory
      .give(objects, stalker, &EntityName::new("ammo_5.45x39_fmj"))
      .expect("given");

    (game, stalker)
  });
  let events: Vec<GameEvent> = attack(&mut stepper, stalker);
  let told: Vec<&WeaponEventKind> = events
    .iter()
    .filter_map(|event| match event {
      GameEvent::Weapon(event) if event.owner == stalker => Some(&event.kind),
      _ => None,
    })
    .collect();
  let reloaded: Option<usize> = told
    .iter()
    .position(|kind| matches!(kind, WeaponEventKind::Reload { .. }));
  let fired: Option<usize> = told
    .iter()
    .position(|kind| matches!(kind, WeaponEventKind::Shot { .. }));

  assert!(
    !told
      .iter()
      .any(|kind| matches!(kind, WeaponEventKind::EmptyClick { .. })),
    "no pull on an empty magazine: {told:?}"
  );
  assert!(
    reloaded.is_some() && reloaded < fired,
    "a reload, then a shot: {told:?}"
  );
  assert!(
    events
      .iter()
      .any(|event| matches!(event, GameEvent::Damage(damage) if damage.hit.target == player_id())),
    "the shots hurt the player"
  );
}

#[test]
fn the_next_ammo_type_unloads_the_loaded_rounds_into_a_box_the_inventory_carries() {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(|| {
    let mut game: GameState = armed_state();

    arm(&mut game, (player_id(), 30));
    let (mut inventory, objects) = edit_inventory(&mut game);

    inventory
      .give(objects, player_id(), &EntityName::new("ammo_5.45x39_fmj"))
      .expect("given");
    inventory
      .give(objects, player_id(), &EntityName::new("ammo_5.45x39_ap"))
      .expect("given");

    game
  });
  let switch = |stepper: &mut SyncTestStepper| -> GameWeaponModel {
    stepper.run([player_control(GameControl::Weapon(WeaponCommand::NextAmmoType))], 150);

    GameWeaponModelRead.build(stepper.get_state()).expect("the rifle drawn")
  };

  stepper.run([], 60);

  // The full carried box has no room, so the 30 unloaded rounds go to a new box.
  let piercing: GameWeaponModel = switch(&mut stepper);

  assert_eq!(
    (
      piercing.ammo.as_ref().map(EntityName::as_str),
      piercing.rounds,
      piercing.carried
    ),
    (Some("ammo_5_45x39_ap"), 30, 0)
  );

  // The first carried box loads again, and the box made by the unload is left.
  let back: GameWeaponModel = switch(&mut stepper);

  assert_eq!(
    (back.ammo.as_ref().map(EntityName::as_str), back.rounds, back.carried),
    (Some("ammo_5_45x39_fmj"), 30, 30),
    "the unloaded rounds' box is carried where the inventory placed it"
  );
}

/// Fired from 20 m with no chance to hit the player, who is at `health`; returns the creatures hit.
fn fire_without_chance(health: f32) -> Vec<ObjectId> {
  // The fixture's spine box, 1 m up and 1 m ahead of the player's feet.
  let chest: Vec3 = Vec3::new(0.0, 1.0, 1.0);
  let shot: Shot = Shot {
    weapon: ObjectId::of_index(91),
    shooter: ObjectId::of_index(90),
    ammo: EntityName::new("ammo_5.45x39_fmj"),
    aim: ShotAim {
      origin: chest + Vec3::Z * 20.0,
      direction: Vec3::NEG_Z,
    },
    dispersion: 0.0,
    speed: 900.0,
    power: 0.5,
    impulse: 100.0,
    range: 500.0,
    armor_piercing: 0.5,
    hit_probability: 0.0,
    pellets: 1,
    is_ricochet_allowed: true,
  };

  SyncTestStepper::new(|| {
    let mut game: GameState = armed_state();

    game.world.objects.set_creature(player_id(), ObjectCreature { health });
    game.world.stores.bullets.push(Bullet::fire(&shot, shot.aim.direction));

    game
  })
  .run([], 5)
  .iter()
  .filter_map(|event| match event {
    GameEvent::Bullet(hit) => hit.target.map(|target| target.object),
    _ => None,
  })
  .collect()
}

#[test]
fn anothers_bullet_of_no_chance_misses_the_living_player_and_hits_it_dead() {
  assert_eq!(fire_without_chance(1.0), []);
  assert_eq!(fire_without_chance(0.0).first(), Some(&player_id()));
}

/// Shot, bullet hit, and damage with the health lost and the wound.
type FirstPull = (Option<Shot>, Option<BulletHit>, Option<(Hit, f32, f32)>);

/// Orders the stalkers in the order of `attackers`, in one tick. The damage omits the target's remaining health, which
/// the other's hit also changes.
fn fire_together(attackers: &[usize]) -> [FirstPull; 2] {
  let (mut stepper, stalkers): (SyncTestStepper, [ObjectId; 2]) = SyncTestStepper::new_in_any_order(|| {
    let mut game: GameState = armed_state();
    let stalkers: [ObjectId; 2] = [add_shooter_at(&mut game, 0.0), add_shooter_at(&mut game, 0.1)];

    for stalker in stalkers {
      arm(&mut game, (stalker, 30));
    }

    (game, stalkers)
  });
  let commands: Vec<GameCommand> = attackers
    .iter()
    .map(|index| {
      world_command(GameWorldCommand::Attack(GameAttackCommand {
        attacker: stalkers[*index].get_raw(),
        target: Some(player_id().get_raw()),
      }))
    })
    .collect();
  let events: Vec<GameEvent> = stepper.run(commands, 60 + 2 * AttackOrder::PERIOD);

  stalkers.map(|stalker| {
    (
      events.iter().find_map(|event| match event {
        GameEvent::Shot(shot) if shot.shooter == stalker => Some(shot.clone()),
        _ => None,
      }),
      events.iter().find_map(|event| match event {
        GameEvent::Bullet(hit) if hit.owner == stalker => Some(hit.clone()),
        _ => None,
      }),
      events.iter().find_map(|event| match event {
        GameEvent::Damage(damage) if damage.hit.owner == stalker => {
          Some((damage.hit.clone(), damage.harm.lost, damage.wound))
        }
        _ => None,
      }),
    )
  })
}

#[test]
fn two_holders_firing_in_one_tick_shoot_hit_and_damage_the_same_in_any_order() {
  let together: [FirstPull; 2] = fire_together(&[0, 1]);
  let [first, second] = &together;

  for (shot, bullet, damage) in &together {
    assert!(
      shot.is_some() && bullet.is_some() && damage.is_some(),
      "each stalker shoots, hits and damages the player: {together:?}"
    );
  }

  // A wound's size draws by the target's count of hits in the tick, so a second hit gets the next draw.
  let without_wound = |(shot, bullet, damage): &FirstPull| {
    (
      shot.clone(),
      bullet.clone(),
      damage.as_ref().map(|(hit, lost, _)| (hit.clone(), *lost)),
    )
  };

  assert_eq!(
    without_wound(&fire_together(&[0])[0]),
    without_wound(first),
    "the first stepped alone"
  );
  assert_eq!(
    without_wound(&fire_together(&[1])[1]),
    without_wound(second),
    "the second stepped alone"
  );
}

fn fire_twice() -> (Vec<Shot>, ViewState) {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(|| {
    let mut game: GameState = armed_state();

    arm(&mut game, (player_id(), 30));

    game
  });
  let pull = |stepper: &mut SyncTestStepper| {
    [
      stepper.run(
        [player_control(GameControl::Weapon(WeaponCommand::Fire {
          is_down: true,
        }))],
        1,
      ),
      stepper.run(
        [player_control(GameControl::Weapon(WeaponCommand::Fire {
          is_down: false,
        }))],
        19,
      ),
    ]
    .concat()
  };

  stepper.run([], 60);

  let events: Vec<GameEvent> = [pull(&mut stepper), pull(&mut stepper)].concat();
  let shots: Vec<Shot> = events
    .into_iter()
    .filter_map(|event| match event {
      GameEvent::Shot(shot) => Some(shot),
      _ => None,
    })
    .collect();
  let view: ViewState = stepper
    .get_state()
    .world
    .stores
    .views
    .get(player_id())
    .copied()
    .expect("the player's view");

  (shots, view)
}

#[test]
fn a_change_of_difficulty_scales_the_players_next_shot() {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(|| {
    let mut game: GameState = with_difficulties(armed_state(), DIFFICULTIES);

    arm(&mut game, (player_id(), 30));

    game
  });
  // The rifle is drawn.
  stepper.run([], 60);

  let mut fire = |presses: Vec<GameCommand>| -> f32 {
    let mut events: Vec<GameEvent> = stepper.run(
      presses
        .into_iter()
        .chain([player_control(GameControl::Weapon(WeaponCommand::Fire {
          is_down: true,
        }))]),
      1,
    );

    events.extend(stepper.run(
      [player_control(GameControl::Weapon(WeaponCommand::Fire {
        is_down: false,
      }))],
      100,
    ));

    events
      .iter()
      .find_map(|event| match event {
        GameEvent::Shot(shot) => Some(shot.power),
        _ => None,
      })
      .expect("a shot")
  };
  let normal: f32 = fire(Vec::new());
  let brutal: f32 = fire(vec![world_command(GameWorldCommand::ChangeDifficulty(
    DifficultyCommand::SetPreset {
      difficulty: String::from("my_mod.survival"),
      preset: String::from("brutal"),
    },
  ))]);

  assert!(normal > 0.0);
  assert_eq!(brutal, normal * 0.5);
}

#[test]
fn a_kick_turns_the_players_aim_with_no_presentation_and_the_same_on_every_run() {
  let (shots, view): (Vec<Shot>, ViewState) = fire_twice();

  assert_eq!(shots.len(), 2, "a single shot each pull");
  assert!(view.pitch < 0.0, "the climb raised the view: {view:?}");
  assert!(
    shots[1].aim.direction.y > shots[0].aim.direction.y,
    "the second shot leaves along the raised eye"
  );
}

/// Taken by `stamina_share` after the hit's armour, as in `CActorCondition::ConditionHit`.
#[test]
fn takes_stamina_from_the_player_in_the_tick_a_hit_lands() {
  let (mut stepper, stalker): (SyncTestStepper, ObjectId) = SyncTestStepper::new_with(|| {
    let mut game: GameState = armed_state();
    let stalker: ObjectId = add_shooter(&mut game);

    arm(&mut game, (stalker, 30));

    (game, stalker)
  });
  let order: GameCommand = world_command(GameWorldCommand::Attack(GameAttackCommand {
    attacker: stalker.get_raw(),
    target: Some(player_id().get_raw()),
  }));
  let mut events: Vec<GameEvent> = stepper.run([order], 1);
  let lost = |events: &[GameEvent]| -> Option<f32> {
    events.iter().find_map(|event| match event {
      GameEvent::Damage(damage) if damage.hit.target == player_id() => Some(damage.harm.power_lost),
      _ => None,
    })
  };

  for _ in 1..AttackOrder::PERIOD * 4 {
    if lost(&events).is_some() {
      break;
    }

    events = stepper.run([], 1);
  }

  let stamina: f32 = stepper
    .get_state()
    .world
    .stores
    .stamina
    .get(player_id())
    .expect("the player's stamina")
    .get_value();

  assert!(lost(&events).is_some_and(|lost| lost > 0.0));
  assert!(stamina < 1.0, "a hit took no stamina: {stamina}");
}

/// A-Life also brings a creature online in this tick.
#[test]
fn a_tick_tells_its_shot_before_the_sound_of_a_jump_and_what_alife_switched() {
  let (mut stepper, nearby): (SyncTestStepper, ObjectId) = SyncTestStepper::new_with(|| {
    let mut game: GameState = armed_walking_state();
    let nearby: ObjectId = ObjectId::of_index(1);

    static_data_mut(&mut game).sound_table = Arc::new(MaterialSoundTable::new(BTreeMap::from([(
      0,
      MaterialSoundSet {
        steps: vec![String::from("floor_step")],
        collides: Vec::new(),
      },
    )])));
    arm(&mut game, (player_id(), 30));

    (game, nearby)
  });

  stepper.run([], 60);

  // A trigger pulled fires in the tick after.
  let pulled: Vec<GameEvent> = stepper.run(
    [player_control(GameControl::Weapon(WeaponCommand::Fire {
      is_down: true,
    }))],
    1,
  );

  assert!(!pulled.iter().any(|event| matches!(event, GameEvent::Shot(_))));

  stepper.edit(|game, _| {
    game.world.objects.take_offline(nearby);
    game.world.stores.alife.until_update = Duration::ZERO;
  });

  let events: Vec<GameEvent> = stepper.run([press(MovementAction::Up, true)], 1);
  let shot: Option<usize> = events.iter().position(|event| matches!(event, GameEvent::Shot(_)));
  let sound: Option<usize> = events
    .iter()
    .position(|event| matches!(event, GameEvent::Sound(cue) if cue.kind == SoundKind::Step));
  let switched: Option<usize> = events.iter().position(|event| matches!(event, GameEvent::Alife(_)));

  assert!(
    shot.is_some() && shot < sound && sound < switched,
    "a shot, the jump's sound, then the switch: {events:?}"
  );
}

/// Returns the first shot of the player's rifle and whether it was suppressed, with a suppressor that halves its power
/// put into the rifle's slot where `is_fitted`, and worn by the player itself otherwise.
fn fire_with_suppressor(is_fitted: bool) -> (Shot, bool) {
  let (mut stepper, [rifle, suppressor]): (SyncTestStepper, [ObjectId; 2]) = SyncTestStepper::new_with(|| {
    let mut game: GameState = armed_state();
    let configs = static_data_mut(&mut game);
    let modifier: AttributeModifierDefinition = AttributeModifierDefinition {
      attribute: AttributeName::new(WeaponAttribute::HitPower.get_name()),
      operation: ModifierOperation::Multiply,
      magnitude: 0.5,
    };

    configs.items = Arc::new(ItemDefinitions::new(
      [
        (
          EntityName::new("wpn_ak74"),
          ItemDefinition {
            slots: BTreeMap::from([(String::from("outfit"), 1)]).into(),
            ..create_item(ItemType::Firearm, PRIMARY_SLOT)
          },
        ),
        (
          EntityName::new("suppressor"),
          ItemDefinition {
            gear: ItemGear {
              modifiers: vec![modifier],
              ..ItemGear::default()
            },
            ..create_item(ItemType::Attachment, "outfit")
          },
        ),
      ],
      &configs.attributes,
    ));
    arm(&mut game, (player_id(), 30));

    let rifle: ObjectId = game
      .get_inventory()
      .get_active_item(&game.world.objects, player_id())
      .expect("the rifle in hand");
    let (mut inventory, objects) = edit_inventory(&mut game);
    let suppressor: ObjectId = inventory
      .give(objects, player_id(), &EntityName::new("suppressor"))
      .expect("given");

    (game, [rifle, suppressor])
  });

  if is_fitted {
    stepper.step([player_control(GameControl::Inventory(InventoryCommand::Put {
      holder: rifle.get_raw(),
      item: suppressor.get_raw(),
    }))]);
  }

  stepper.run([], 60);

  let events: Vec<GameEvent> = stepper.run(
    [player_control(GameControl::Weapon(WeaponCommand::Fire {
      is_down: true,
    }))],
    10,
  );
  let shot: Shot = events
    .iter()
    .find_map(|event| match event {
      GameEvent::Shot(shot) => Some(shot.clone()),
      _ => None,
    })
    .expect("a shot");
  let is_suppressed: bool = events.iter().any(|event| {
    matches!(event, GameEvent::Weapon(event) if matches!(event.kind, WeaponEventKind::Shot { is_suppressed: true, .. }))
  });

  (shot, is_suppressed)
}

#[test]
fn what_a_rifle_or_its_holder_wears_changes_a_shot_and_only_what_is_fitted_suppresses_it() {
  let (worn, is_worn_suppressed): (Shot, bool) = fire_with_suppressor(false);
  let (fitted, is_fitted_suppressed): (Shot, bool) = fire_with_suppressor(true);

  assert_eq!((worn.power, fitted.power), (0.3, 0.3), "half of the rifle's 0.6");
  assert!(!is_worn_suppressed);
  assert!(is_fitted_suppressed);
}

/// Attachment that gives the rifle a second attack, with a round that launches a projectile.
const LAUNCHER_DEFINITIONS: &str = "
[entity.launcher]
weapon_attachment = launcher

[weapon_attachment.launcher]
secondary = launcher

[weapon.launcher]
gun.ammo = ammo_5_45x39_ap
gun.magazine_size = 1
gun.fire.rate = 60
gun.fire.modes = single
gun.bullet.speed = 80
gun.bullet.distance = 600
gun.bullet.hit_power = 0.1
gun.bullet.impulse = 1
gun.dispersion.base = 0
gun.recoil.relax_speed = 0
gun.recoil.dispersion = 0
gun.recoil.max_vertical = 0
gun.recoil.max_horizontal = 0
gun.recoil.step_horizontal = 0
gun.misfire.start_condition = 1
gun.misfire.end_probability = 0
gun.wear.first_shot = 0
gun.reload.is_automatic = true
";

/// Creates the armed game whose player holds the rifle, of 30 rounds, a launcher that nothing was ever loaded in, and
/// five rounds for it. Returns the rifle and the launcher.
fn launching_state() -> (GameState, [ObjectId; 2]) {
  let mut game: GameState = armed_state();
  let configs = static_data_mut(&mut game);
  let rounds: ItemDefinition = ItemDefinition {
    box_size: Some(5),
    ..ItemDefinition::new(ItemType::Ammo)
  };

  configs.weapons = Arc::new(read_weapon_configs(&format!(
    "{RIFLE_DEFINITIONS}{LAUNCHER_DEFINITIONS}"
  )));
  configs.items = Arc::new(ItemDefinitions::new(
    [
      (
        EntityName::new("wpn_ak74"),
        ItemDefinition {
          slots: BTreeMap::from([(String::from("outfit"), 1)]).into(),
          ..create_item(ItemType::Firearm, PRIMARY_SLOT)
        },
      ),
      (EntityName::new("launcher"), create_item(ItemType::Attachment, "outfit")),
      (EntityName::new("ammo_5.45x39_ap"), rounds),
    ],
    &configs.attributes,
  ));
  arm(&mut game, (player_id(), 30));

  let rifle: ObjectId = game
    .get_inventory()
    .get_active_item(&game.world.objects, player_id())
    .expect("the rifle in hand");
  let (mut inventory, objects) = edit_inventory(&mut game);
  let launcher: ObjectId = inventory
    .give(objects, player_id(), &EntityName::new("launcher"))
    .expect("given");

  inventory
    .give(objects, player_id(), &EntityName::new("ammo_5.45x39_ap"))
    .expect("given");

  (game, [rifle, launcher])
}

#[test]
fn the_player_switches_to_a_fitted_launcher_and_a_save_keeps_the_attack_and_both_magazines() {
  let (mut stepper, [rifle, launcher]): (SyncTestStepper, [ObjectId; 2]) = SyncTestStepper::new_with(launching_state);
  let read = |stepper: &SyncTestStepper| -> (u16, u16, u32) {
    let model: GameWeaponModel = GameWeaponModelRead.build(stepper.get_state()).expect("a rifle in hand");

    (model.rounds, model.magazine_size, model.carried)
  };

  stepper.step([player_control(GameControl::Inventory(InventoryCommand::Put {
    holder: rifle.get_raw(),
    item: launcher.get_raw(),
  }))]);
  stepper.run([], 60);
  assert_eq!(read(&stepper), (30, 30, 0));

  let key = GameWeaponModelRead.find_key(stepper.get_state());

  stepper.run([player_control(GameControl::Weapon(WeaponCommand::SwitchAttack))], 60);
  assert_ne!(GameWeaponModelRead.find_key(stepper.get_state()), key);
  assert_eq!(read(&stepper), (0, 1, 5));

  let hand: GameHandFrame = stepper.get_state().get_hand_frame().expect("a rifle in hand");

  assert_eq!(hand.hand.attack, WeaponAttack::Fitted(launcher));
  assert_eq!(
    hand.config,
    WeaponConfigKey {
      weapon: EntityName::new("wpn_ak74"),
      attachment: Some(EntityName::new("launcher")),
      is_secondary: true,
    }
  );

  let pull = |stepper: &mut SyncTestStepper| -> usize {
    stepper
      .run(
        [true, false].map(|is_down| player_control(GameControl::Weapon(WeaponCommand::Fire { is_down }))),
        200,
      )
      .iter()
      .filter(|event| matches!(event, GameEvent::Shot(_)))
      .count()
  };

  assert_eq!((pull(&mut stepper), read(&stepper)), (0, (1, 1, 4)), "a pull loads it");
  assert_eq!(
    (pull(&mut stepper), read(&stepper)),
    (1, (1, 1, 3)),
    "it loads the next round by itself"
  );

  let state: &GameState = stepper.get_state();
  let digest: GameStateDigest = GameStateDigest::of(0, state);
  let body: Vec<u8> = state
    .take_saved()
    .encode(&state.static_data.get_state_keys())
    .expect("a save");
  let mut loaded: GameState = launching_state().0;
  let (saved, notes): (GameSaved, Vec<StateReadNote>) = loaded.read_saved(&body).expect("a body");

  assert!(notes.is_empty(), "{notes:?}");
  loaded.load_saved(saved).expect("loaded");
  assert_eq!(GameStateDigest::of(0, &loaded), digest);
}

#[test]
fn a_launcher_taken_off_is_unloaded_into_the_players_ammo() {
  let (mut stepper, [rifle, launcher]): (SyncTestStepper, [ObjectId; 2]) = SyncTestStepper::new_with(launching_state);
  let round: EntityName = EntityName::new("ammo_5.45x39_ap");
  let count = |stepper: &SyncTestStepper| -> (u16, u32) {
    let state: &GameState = stepper.get_state();
    let objects: &ObjectRegistry = &state.world.objects;
    let items: Vec<ObjectId> = state
      .get_inventory()
      .list_ready(objects, state.world.player)
      .into_iter()
      .map(|(item, _)| item)
      .collect();

    (
      objects.get_weapons().get(launcher).map_or(0, |row| row.rounds),
      Weapons::count_carried(objects, &items, &round),
    )
  };

  stepper.step([player_control(GameControl::Inventory(InventoryCommand::Put {
    holder: rifle.get_raw(),
    item: launcher.get_raw(),
  }))]);
  stepper.run([], 60);
  stepper.run([player_control(GameControl::Weapon(WeaponCommand::SwitchAttack))], 60);
  stepper.run([player_control(GameControl::Weapon(WeaponCommand::Reload))], 200);
  assert_eq!(count(&stepper), (1, 4));

  stepper.step([player_control(GameControl::Inventory(InventoryCommand::Move {
    item: launcher.get_raw(),
    slot: None,
  }))]);
  assert_eq!(count(&stepper), (0, 5), "in the tick that takes it off");
}
