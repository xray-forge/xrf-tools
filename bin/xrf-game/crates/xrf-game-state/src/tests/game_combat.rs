//! Holds that a creature told to attack fires the firearm in its hands at the player and its bullets take the player's
//! health through the tick's phases, holders firing in one tick the same whatever order they step in, that a firearm's
//! rounds load from and unload into the boxes the inventory places, and that a recoil's kick turns the player's aim as
//! game state, the same on every run of the same commands with no presentation running, and that the tick's channels
//! are handed out in the order its phases step and are empty between ticks.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use xrf_game_ballistics::{Bullet, BulletHit};
use xrf_game_behaviour::AttackController;
use xrf_game_contract::{Hit, MovementAction, Shot, ShotAim, SoundKind, ViewState, WeaponCommand};
use xrf_game_health::CreatureDeath;
use xrf_game_loop::{LoopModelRead, LoopStepper};
use xrf_game_objects::{ObjectCreature, ObjectId};
use xrf_game_sound::{MaterialSoundSet, MaterialSoundTable};
use xrf_game_weapons::WeaponEventKind;
use xrf_math::glam::Vec3;

use crate::fixtures::combat_fixtures::{
  add_shooter, add_shooter_at, arm, armed_state, armed_walking_state, attack, run,
};
use crate::fixtures::fixture_states::{edit_inventory, player_control, player_id, press, static_data_mut};
use crate::model::weapon::game_weapon_model::GameWeaponModel;
use crate::model::weapon::game_weapon_model_read::GameWeaponModelRead;
use crate::state::game_attack_command::GameAttackCommand;
use crate::state::game_command::GameCommand;
use crate::state::game_control::GameControl;
use crate::state::game_event::GameEvent;
use crate::state::game_state::GameState;
use crate::state::game_world_command::GameWorldCommand;

#[test]
fn a_stalker_told_to_attack_shoots_the_player_and_takes_its_health() {
  let mut game: GameState = armed_state();
  let stalker: ObjectId = add_shooter(&mut game);

  arm(&mut game, (stalker, 30));

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), game);
  let events: Vec<GameEvent> = attack(&mut stepper, stalker);
  let shots: usize = events
    .iter()
    .filter(|event| matches!(event, GameEvent::Shot(shot) if shot.shooter == stalker))
    .count();
  let damages: Vec<f32> = events
    .iter()
    .filter_map(|event| match event {
      GameEvent::Damage(damage) if damage.hit.target == player_id() && damage.hit.owner == stalker => Some(damage.lost),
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

  // Each hit takes 0.6 of the player's health, so the second kills it and the stalker stops pulling.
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
fn a_stalker_whose_magazine_is_empty_reloads_from_what_it_carries_before_it_fires() {
  let mut game: GameState = armed_state();
  let stalker: ObjectId = add_shooter(&mut game);

  arm(&mut game, (stalker, 0));
  let (mut inventory, objects) = edit_inventory(&mut game);

  inventory.give(objects, (stalker, "ammo_5.45x39_fmj")).expect("given");

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), game);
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
  let mut game: GameState = armed_state();

  arm(&mut game, (player_id(), 30));
  let (mut inventory, objects) = edit_inventory(&mut game);

  inventory
    .give(objects, (player_id(), "ammo_5.45x39_fmj"))
    .expect("given");
  inventory
    .give(objects, (player_id(), "ammo_5.45x39_ap"))
    .expect("given");

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), game);
  let switch = |stepper: &mut LoopStepper<GameState>| -> GameWeaponModel {
    run(
      stepper,
      vec![player_control(GameControl::Weapon(WeaponCommand::NextAmmoType))],
      150,
    );

    GameWeaponModelRead.build(stepper.get_state()).expect("the rifle drawn")
  };

  run(&mut stepper, Vec::new(), 60);

  // The 30 rounds loaded go to a new box, the full one carried having no room, and the armour-piercing box loads.
  let piercing: GameWeaponModel = switch(&mut stepper);

  assert_eq!(
    (piercing.ammo.as_deref(), piercing.rounds, piercing.carried),
    (Some("ammo_5.45x39_ap"), 30, 0)
  );

  // Switched back, the first box carried loads, and the box the unload made is what is left.
  let back: GameWeaponModel = switch(&mut stepper);

  assert_eq!(
    (back.ammo.as_deref(), back.rounds, back.carried),
    (Some("ammo_5.45x39_fmj"), 30, 30),
    "the unloaded rounds' box is carried where the inventory placed it"
  );
}

/// The creatures hit by another's bullet of no chance to hit the player from afar, fired at its chest from 20 m, the
/// player at `health`.
fn fire_without_chance(health: f32) -> Vec<ObjectId> {
  let mut game: GameState = armed_state();
  // The fixture's spine box, 1 m up and 1 m ahead of the player's feet.
  let chest: Vec3 = Vec3::new(0.0, 1.0, 1.0);
  let shot: Shot = Shot {
    weapon: ObjectId::of_index(91),
    shooter: ObjectId::of_index(90),
    ammo: String::from("ammo_5.45x39_fmj"),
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

  game.world.objects.set_creature(player_id(), ObjectCreature { health });
  game.world.stores.bullets.push(Bullet::fire(&shot, shot.aim.direction));

  run(&mut LoopStepper::new(Duration::from_millis(10), game), Vec::new(), 5)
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

/// A stalker's first pull: its shot, its bullet's hit, and the damage it did with the health lost and the wound.
type FirstPull = (Option<Shot>, Option<BulletHit>, Option<(Hit, f32, f32)>);

/// Two armed stalkers beside each other, the first made first, with the attackers ordered in `attackers`' order (0 the
/// first, 1 the second) in one tick; answers the shot, bullet and damage of each stalker's first pull, by stalker, a
/// damage without the health its target stands at, which the other's hit also takes.
fn fire_together(attackers: &[usize]) -> [FirstPull; 2] {
  let mut game: GameState = armed_state();
  let stalkers: [ObjectId; 2] = [add_shooter_at(&mut game, 0.0), add_shooter_at(&mut game, 0.1)];

  for stalker in stalkers {
    arm(&mut game, (stalker, 30));
  }

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), game);
  let commands: Vec<GameCommand> = attackers
    .iter()
    .map(|index| {
      GameCommand::World(GameWorldCommand::Attack(GameAttackCommand {
        attacker: stalkers[*index].get_raw(),
        target: Some(player_id().get_raw()),
      }))
    })
    .collect();
  let events: Vec<GameEvent> = run(&mut stepper, commands, 60 + 2 * AttackController::PERIOD);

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
          Some((damage.hit.clone(), damage.lost, damage.wound))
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

  assert_eq!(
    fire_together(&[1, 0]),
    together,
    "the orders listed the other way round"
  );

  // A wound's size draws from its target's stream by the target's count of hits in the tick, so a second hit on the
  // player in the same tick draws its next; the rest is each holder's own.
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

/// Fires the player's rifle twice, a second apart, from the same new game, answering the shots and the view after.
fn fire_twice() -> (Vec<Shot>, ViewState) {
  let mut game: GameState = armed_state();

  arm(&mut game, (player_id(), 30));

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), game);
  let pull = |stepper: &mut LoopStepper<GameState>| {
    [
      run(
        stepper,
        vec![player_control(GameControl::Weapon(WeaponCommand::Fire {
          is_down: true,
        }))],
        1,
      ),
      run(
        stepper,
        vec![player_control(GameControl::Weapon(WeaponCommand::Fire {
          is_down: false,
        }))],
        19,
      ),
    ]
    .concat()
  };

  run(&mut stepper, Vec::new(), 60);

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
fn a_kick_turns_the_players_aim_with_no_presentation_and_the_same_on_every_run() {
  let (shots, view): (Vec<Shot>, ViewState) = fire_twice();

  assert_eq!(shots.len(), 2, "a single shot each pull");
  assert!(view.pitch < 0.0, "the climb raised the view: {view:?}");
  assert!(
    shots[1].aim.direction.y > shots[0].aim.direction.y,
    "the second shot leaves along the raised eye"
  );
  assert_eq!(fire_twice(), (shots, view), "a run of the same commands kicks the same");
}

/// Each hit costs the player stamina in the tick it lands, its power by the condition's `power_hit_part`, as
/// `CActorCondition::ConditionHit` takes power after the hit's armour.
#[test]
fn takes_stamina_from_the_player_in_the_tick_a_hit_lands() {
  let mut game: GameState = armed_state();
  let stalker: ObjectId = add_shooter(&mut game);

  arm(&mut game, (stalker, 30));

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), game);
  let order: GameCommand = GameCommand::World(GameWorldCommand::Attack(GameAttackCommand {
    attacker: stalker.get_raw(),
    target: Some(player_id().get_raw()),
  }));
  let mut events: Vec<GameEvent> = run(&mut stepper, vec![order], 1);
  let lost = |events: &[GameEvent]| -> Option<f32> {
    events.iter().find_map(|event| match event {
      GameEvent::Damage(damage) if damage.hit.target == player_id() => Some(damage.power_lost),
      _ => None,
    })
  };

  for _ in 1..AttackController::PERIOD * 4 {
    if lost(&events).is_some() {
      break;
    }

    events = run(&mut stepper, Vec::new(), 1);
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

#[test]
fn ticks_that_shoot_and_hit_leave_every_channel_empty_between_them() {
  let mut game: GameState = armed_state();
  let stalker: ObjectId = add_shooter(&mut game);

  arm(&mut game, (stalker, 30));

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), game);
  let events: Vec<GameEvent> = attack(&mut stepper, stalker);

  assert!(events.iter().any(|event| matches!(event, GameEvent::Damage(_))));
  assert!(stepper.get_state().channels.is_empty());
}

/// The player shoots as it jumps, in the tick A-Life brings a creature near it online.
#[test]
fn a_tick_tells_its_shot_before_the_sound_of_a_jump_and_what_alife_switched() {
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

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), game);

  run(&mut stepper, Vec::new(), 60);

  // A trigger pulled fires in the tick after.
  let pulled: Vec<GameEvent> = run(
    &mut stepper,
    vec![player_control(GameControl::Weapon(WeaponCommand::Fire {
      is_down: true,
    }))],
    1,
  );

  assert!(!pulled.iter().any(|event| matches!(event, GameEvent::Shot(_))));

  stepper
    .restore(61, |game: &mut GameState| {
      game.world.objects.take_offline(nearby);
      game.world.stores.alife.until_update = Duration::ZERO;

      Ok(())
    })
    .expect("the creature offline, A-Life due");

  let events: Vec<GameEvent> = run(&mut stepper, vec![press(MovementAction::Up, true)], 1);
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
