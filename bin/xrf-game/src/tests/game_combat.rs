//! Holds that a creature told to attack fires the firearm in its hands at the player and its bullets take the player's
//! health through the tick's phases, and that a recoil's kick turns the player's aim as game state, the same on every
//! run of the same commands with no presentation running.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use xrf_game_body::HitBoxCache;
use xrf_game_body::fixtures::fixture_skeletons::FixtureSkeletons;
use xrf_game_combat::{Shot, ViewState};
use xrf_game_config::ConfigFile;
use xrf_game_health::{CreatureDeath, HealthConfigs};
use xrf_game_inventory::{Inventory, InventoryConfig, ItemConfig, ItemConfigs};
use xrf_game_loop::LoopStepper;
use xrf_game_objects::{ObjectCreature, ObjectId, ObjectPlace, ObjectRecord, ObjectVisual, ObjectWeapon};
use xrf_game_weapons::{HandsMotion, HandsMotions, WeaponCommand, WeaponConfigs, WeaponEventKind};
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::creature::attack_controller::AttackController;
use crate::state::game_attack_command::GameAttackCommand;
use crate::state::game_command::GameCommand;
use crate::state::game_event::GameEvent;
use crate::state::game_state::GameState;
use crate::tests::fixtures::{LEVEL, STALKERS, player_id, record, state};

/// A rifle drawn in half a second and fired at 600 rounds a minute, its ammo, and the stalker section every fixture
/// creature names, whose immunity takes a bullet whole.
const SYSTEM: &str = "\
[wpn_ak74]
class = WP_AK74
hud = wpn_ak74_hud
rpm = 600
fire_modes = 1, -1
ammo_class = ammo_5.45x39_fmj
ammo_mag_size = 30
fire_dispersion_base = 0.5
hit_power = 0.6, 0.5, 0.4
hit_impulse = 120
fire_distance = 600
bullet_speed = 900
PDM_disp_base = 1
cam_return = 0
cam_relax_speed = 10
cam_dispersion = 0.5
cam_dispersion_frac = 1
cam_dispersion_inc = 0.1
cam_max_angle = 2
cam_max_angle_horz = 50
cam_step_angle_horz = 1

[wpn_ak74_hud]
anm_idle = hand_idle
anm_shots = hand_shoot
anm_show = hand_draw
anm_hide = hand_hide
anm_reload = hand_reload

[ammo_5.45x39_fmj]
impair = 1

[creature_immunities]
fire_wound_immunity = 1

[stalker_condition]
health_hit_part = 1

[stalker]
class = AI_STL_S
immunities_sect = creature_immunities
condition_sect = stalker_condition
";

/// Ticks to run an attack: a draw, then six pulls.
const ATTACK_TICKS: u64 = 60 + 6 * AttackController::PERIOD;

/// The fixture's game armed: the rifle's configs and items, the fixture's skeletons, the stalker section's health, and
/// the player a creature at full health wearing the fixture's visual, standing unturned at the origin.
fn armed_state() -> GameState {
  let system: ConfigFile = ConfigFile::parse("system.ltx", SYSTEM).expect("parsed");
  let motion = |length: f32, is_stopped_at_end: bool| HandsMotion {
    length,
    speed: 1.0,
    is_stopped_at_end,
    marks: Vec::new(),
  };
  let hands: HandsMotions = HandsMotions::new([
    (String::from("hand_draw"), motion(0.5, true)),
    (String::from("hand_hide"), motion(0.4, true)),
    (String::from("hand_idle"), motion(2.0, false)),
    (String::from("hand_shoot"), motion(0.1, true)),
    (String::from("hand_reload"), motion(1.0, true)),
  ]);
  let rifle: ItemConfig = ItemConfig {
    weight: 3.0,
    slot: Some(InventoryConfig::RIFLE_SLOT),
    is_ruck_default: false,
    ammo_classes: vec![String::from("ammo_5.45x39_fmj")],
    ..ItemConfig::default()
  };
  let ammo: ItemConfig = ItemConfig {
    weight: 0.3,
    box_size: Some(30),
    ..ItemConfig::default()
  };
  let mut game: GameState = state();
  let player: ObjectId = player_id();

  game.static_data.weapons = Arc::new(WeaponConfigs::read(&system, &hands));
  game.static_data.health = HealthConfigs::read(&system);
  game.static_data.hit_boxes = HitBoxCache::new(Arc::new(FixtureSkeletons::of_fixture()), BTreeMap::new());
  game.inventory = Inventory::new(
    InventoryConfig::default(),
    Arc::new(ItemConfigs::new([
      (String::from("wpn_ak74"), ClsId::WpAk74, rifle),
      (String::from("ammo_5.45x39_fmj"), ClsId::AmmoS, ammo),
    ])),
  );
  game.world.objects.set_creature(player, ObjectCreature { health: 1.0 });
  game.world.objects.set_visual(
    player,
    ObjectVisual::of_name(FixtureSkeletons::VISUAL).expect("a visual"),
  );
  game.world.objects.teleport_to(
    player,
    ObjectPlace {
      position: Vec3::ZERO,
      direction: Vec3::ZERO,
      level: Some(LEVEL),
      game_vertex: Some(0),
      level_vertex: Some(0),
    },
  );
  game.world.objects.bring_online(player, 0);

  game
}

/// Gives `owner` the rifle loaded with `rounds` in its hands.
fn arm(game: &mut GameState, (owner, rounds): (ObjectId, u16)) {
  let rifle: ObjectId = game
    .inventory
    .give(&mut game.world.objects, (owner, "wpn_ak74"), 0)
    .expect("given");

  game.world.objects.set_weapon(
    rifle,
    ObjectWeapon {
      rounds,
      ammo_type: 0,
      addon_flags: 0,
    },
  );

  // The player takes what it is given in hand; a stalker must be told to.
  if game.inventory.get_active_slot(owner) != InventoryConfig::RIFLE_SLOT {
    game
      .inventory
      .activate(&game.world.objects, owner, InventoryConfig::RIFLE_SLOT)
      .expect("the rifle in hand");
  }
}

/// Steps `stepper` `count` ticks taking `commands` at the first, answering every event told.
fn run(stepper: &mut LoopStepper<GameState>, commands: Vec<GameCommand>, count: u64) -> Vec<GameEvent> {
  let mut events: Vec<GameEvent> = stepper.step(commands).expect("a step");

  for _ in 1..count {
    events.extend(stepper.step([]).expect("a step"));
  }

  events
}

/// Stands an online stalker at full health where its eye looks at the player's chest through the fixture's spine box,
/// which stands 1 m up and 1 m ahead of the player's feet, from 4 m off; answers its id.
fn add_shooter(game: &mut GameState) -> ObjectId {
  let stalker: ObjectId = game
    .world
    .objects
    .create(
      ObjectRecord {
        direction: Vec3::ZERO,
        ..record(
          String::from("shooter"),
          ClsId::AiStlS,
          Vec3::new(0.0, -1.5, 4.0),
          STALKERS + 1,
        )
      },
      Some(LEVEL),
    )
    .expect("a free id");

  game.world.objects.set_creature(stalker, ObjectCreature { health: 1.0 });
  game.world.objects.bring_online(stalker, 0);

  stalker
}

/// Orders `stalker` to attack the player and runs the attack's ticks, answering its events.
fn attack(stepper: &mut LoopStepper<GameState>, stalker: ObjectId) -> Vec<GameEvent> {
  run(
    stepper,
    vec![GameCommand::Attack(GameAttackCommand {
      attacker: stalker.get_raw(),
      target: Some(player_id().get_raw()),
    })],
    ATTACK_TICKS,
  )
}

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
  game
    .inventory
    .give(&mut game.world.objects, (stalker, "ammo_5.45x39_fmj"), 0)
    .expect("given");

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

/// Fires the player's rifle twice, a second apart, from the same new game, answering the shots and the view after.
fn fire_twice() -> (Vec<Shot>, ViewState) {
  let mut game: GameState = armed_state();

  arm(&mut game, (player_id(), 30));

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), game);
  let pull = |stepper: &mut LoopStepper<GameState>| {
    [
      run(
        stepper,
        vec![GameCommand::Weapon(WeaponCommand::Fire { is_down: true })],
        1,
      ),
      run(
        stepper,
        vec![GameCommand::Weapon(WeaponCommand::Fire { is_down: false })],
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

#[test]
fn reads_an_attack_order_for_the_player_unless_a_target_or_off_is_named() {
  use crate::console::commands::game_attack_commands::GameAttackCommands;

  assert_eq!(
    GameAttackCommands::read_command("12", Some(1)),
    Ok(GameAttackCommand {
      attacker: 12,
      target: Some(1),
    })
  );
  assert_eq!(
    GameAttackCommands::read_command("12 7", Some(1)).map(|command| command.target),
    Ok(Some(7))
  );
  assert_eq!(
    GameAttackCommands::read_command("12 off", Some(1)).map(|command| command.target),
    Ok(None)
  );
  assert!(GameAttackCommands::read_command("", Some(1)).is_err());
}
