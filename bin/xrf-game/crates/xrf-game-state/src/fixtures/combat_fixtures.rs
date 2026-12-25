//! An armed test game: a rifle, its two ammo types and a stalker section, the player a creature, and stalkers standing
//! to shoot it, shared by the combat and script tests.

use std::sync::Arc;

use xrf_game_behaviour::AttackOrder;
use xrf_game_body::fixtures::fixture_skeletons::FixtureSkeletons;
use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_health::HealthConfigs;
use xrf_game_inventory::{InventoryConfig, ItemDefinition, ItemDefinitions};
use xrf_game_loop::LoopStepper;
use xrf_game_objects::{
  ObjectCreature, ObjectId, ObjectPlace, ObjectRecord, ObjectVisual, ObjectWeapon, TeleportCause,
};
use xrf_game_weapons::{HandsMotion, HandsMotions, WeaponConfigs};
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::fixtures::fixture_states::{
  LEVEL, STALKERS, edit_inventory, fixture_visuals, player_id, record, state, static_data_mut, walking_state,
};
use crate::fixtures::weapon_definition_fixtures::read_weapon_definitions;
use crate::state::game_attack_command::GameAttackCommand;
use crate::state::game_command::GameCommand;
use crate::state::game_event::GameEvent;
use crate::state::game_state::GameState;
use crate::state::game_static_data::GameStaticData;
use crate::state::game_world_command::GameWorldCommand;

/// The sections of a rifle and its two ammo types, and the stalker section every fixture creature names, whose immunity
/// takes a bullet whole.
const SYSTEM: &str = "\
[wpn_ak74]
class = WP_AK74

[ammo_5.45x39_fmj]

[ammo_5.45x39_ap]

[creature_immunities]
fire_wound_immunity = 1

[stalker_condition]
health_hit_part = 1

[stalker]
class = AI_STL_S
immunities_sect = creature_immunities
condition_sect = stalker_condition
";

/// The rifle fired at 600 rounds a minute with the sound [`SHOT`], and its two ammo types, for the sections of a
/// `system.ltx` naming them. The hud it names is [`RIFLE_HUD`], or a test's own.
pub const RIFLE_DEFINITIONS: &str = "\
[weapon.wpn_ak74]
kind = magazined
ammo = ammo_5_45x39_fmj, ammo_5_45x39_ap
magazine_size = 30
fire.rate = 600
fire.modes = single, automatic
bullet.speed = 900
bullet.distance = 600
bullet.hit_power = 0.6
bullet.veteran_hit_power = 0.5
bullet.stalker_hit_power = 0.4
bullet.impulse = 120
dispersion.base = 0.5
recoil.relax_speed = 10
recoil.dispersion = 0.5
recoil.dispersion_increment = 0.1
recoil.dispersion_fraction = 1
recoil.max_vertical = 2
recoil.max_horizontal = 50
recoil.step_horizontal = 1
recoil.is_returning = false
misfire.start_condition = 0.5
misfire.end_probability = 0
wear.first_shot = 0
hud = wpn_ak74_hud
sounds.shot.1.files = weapons\\ak74_shot

[ammo.ammo_5_45x39_fmj]
wear_factor = 1

[ammo.ammo_5_45x39_ap]
wear_factor = 1
";

/// The rifle's hud, whose hands draw it in half a second.
pub const RIFLE_HUD: &str = "
[weapon_hud.wpn_ak74_hud]
visual = weapons\\wpn_ak74_hud
motions.idle.motion = hand_idle
motions.shot.motion = hand_shoot
motions.draw.motion = hand_draw
motions.holster.motion = hand_hide
motions.reload.motion = hand_reload
";

/// The sound the rifle fires with, which no creature hears until a test gives it a range.
#[cfg(test)]
pub(crate) const SHOT: &str = "weapons\\ak74_shot";

/// Ticks to run an attack: a draw, then six pulls.
pub(crate) const ATTACK_TICKS: u64 = 60 + 6 * AttackOrder::PERIOD;

/// The fixture's game armed: the rifle's configs and items, the fixture's skeletons, the stalker section's health, and
/// the player a creature at full health wearing the fixture's visual, standing unturned at the origin.
pub fn armed_state() -> GameState {
  arm_game(state())
}

/// The game of [`armed_state`] with the player on foot on the walking state's floor.
pub fn armed_walking_state() -> GameState {
  arm_game(walking_state())
}

/// Arms `game` as [`armed_state`] describes.
fn arm_game(mut game: GameState) -> GameState {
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
  let rifle: ItemDefinition = ItemDefinition {
    weight: 3.0,
    slot: Some(InventoryConfig::RIFLE_SLOT),
    is_ruck_default: false,
    ..ItemDefinition::new(ClsId::WpAk74)
  };
  let ammo: ItemDefinition = ItemDefinition {
    weight: 0.3,
    box_size: Some(30),
    ..ItemDefinition::new(ClsId::AmmoS)
  };
  let player: ObjectId = player_id();

  let configs: &mut GameStaticData = static_data_mut(&mut game);

  configs.weapons = Arc::new(WeaponConfigs::read(
    &system,
    &read_weapon_definitions(&system, &format!("{RIFLE_DEFINITIONS}{RIFLE_HUD}")),
    &hands,
    &mut ConfigIssues::default(),
  ));
  configs.health = HealthConfigs::read(&system, Arc::default());
  configs.items = Arc::new(
    ItemDefinitions::new([
      (String::from("wpn_ak74"), rifle),
      (String::from("ammo_5.45x39_fmj"), ammo.clone()),
      (String::from("ammo_5.45x39_ap"), ammo),
    ])
    .with_ammo_classes(
      "wpn_ak74",
      vec![String::from("ammo_5.45x39_fmj"), String::from("ammo_5.45x39_ap")],
    ),
  );
  game.caches.enter_level(fixture_visuals());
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
    TeleportCause::Pose,
  );
  game.world.objects.bring_online(player, 0);

  game
}

/// Gives `owner` the rifle loaded with `rounds` in its hands.
pub fn arm(game: &mut GameState, (owner, rounds): (ObjectId, u16)) {
  let (mut inventory, objects) = edit_inventory(game);
  let rifle: ObjectId = inventory.give(objects, owner, "wpn_ak74").expect("given");

  game.world.objects.set_weapon(
    rifle,
    ObjectWeapon {
      rounds,
      ammo_type: 0,
      addon_flags: 0,
    },
  );

  // The player takes what it is given in hand; a stalker must be told to.
  if game.get_inventory().get_active_slot(owner) != InventoryConfig::RIFLE_SLOT {
    let (mut inventory, objects) = edit_inventory(game);

    inventory
      .activate(objects, owner, InventoryConfig::RIFLE_SLOT)
      .expect("the rifle in hand");
  }
}

/// Steps `stepper` `count` ticks taking `commands` at the first, answering every event told.
pub(crate) fn run(stepper: &mut LoopStepper<GameState>, commands: Vec<GameCommand>, count: u64) -> Vec<GameEvent> {
  let mut events: Vec<GameEvent> = stepper.step(commands).expect("a step");

  for _ in 1..count {
    events.extend(stepper.step([]).expect("a step"));
  }

  events
}

/// Stands an online stalker at full health where its eye looks at the player's chest through the fixture's spine box,
/// which stands 1 m up and 1 m ahead of the player's feet, from 4 m off; answers its id.
pub fn add_shooter(game: &mut GameState) -> ObjectId {
  add_shooter_at(game, 0.0)
}

/// Stands an online stalker at full health as [`add_shooter`] does, `aside` metres to the side; answers its id.
pub(crate) fn add_shooter_at(game: &mut GameState, aside: f32) -> ObjectId {
  let stalker: ObjectId = game
    .world
    .objects
    .create(
      ObjectRecord {
        direction: Vec3::ZERO,
        ..record(
          String::from("shooter"),
          ClsId::AiStlS,
          Vec3::new(aside, -1.5, 4.0),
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
pub fn attack(stepper: &mut LoopStepper<GameState>, stalker: ObjectId) -> Vec<GameEvent> {
  run(
    stepper,
    vec![GameCommand::World(GameWorldCommand::Attack(GameAttackCommand {
      attacker: stalker.get_raw(),
      target: Some(player_id().get_raw()),
    }))],
    ATTACK_TICKS,
  )
}
