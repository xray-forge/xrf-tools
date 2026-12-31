//! The time to kill is weighed from definitions, as the game itself weighs its shots and hits.

use xrf_error::XrfResult;
use xrf_game_objects::EntityName;

use crate::fixtures::combat_fixtures::{RIFLE_DEFINITIONS, RIFLE_HUD, armed_state};
use crate::fixtures::definition_fixtures::{DAMAGE_TYPES, read_definitions};
use crate::fixtures::fixture_states::{player_id, world_command};
use crate::fixtures::sync_test_stepper::SyncTestStepper;
use crate::fixtures::text_config_source::TextConfigSource;
use crate::state::game_hit_command::GameHitCommand;
use crate::state::game_world_command::GameWorldCommand;
use crate::time_to_kill::shots_to_kill::ShotsToKill;
use crate::time_to_kill::time_to_kill_request::TimeToKillRequest;
use crate::time_to_kill::time_to_kill_row::TimeToKillRow;
use crate::time_to_kill::time_to_kill_table::TimeToKillTable;

const DEFINITIONS: &str = "\
[entity.stalker]
creature = stalker

[entity.actor]
creature = actor
inventory = actor

[creature.stalker]
type = stalker
health = stalker

[creature.actor]
type = actor
health = stalker

[creature_health.stalker.hit_scales]
groups.1 = { bones = [jaw], hit = 0.5, wound = 1 }
groups.2 = { bones = [horn], hit = 0, wound = 1 }

[creature_visual.actors.suit]
immunities = light

[hit_immunities.light]
factors.bullet = 0.25

[body_zone.head]
bones = skull, jaw

[body_zone.horns]
bones = skull, horn

[equip_type.outfit]

[slot.outfit]
order = 10
takes = outfit
worn_share = full

[creature_inventory.actor]
max_weight = 50
slots.outfit = 1

[entity.vest]
item = vest
armor = vest

[item.vest]
type = miscellaneous
weight = 0
cost = 0
equip_types = outfit
gear.modifiers.1 = { attribute = protection_bullet, magnitude = 0.1 }

[armor.vest]
bullets.hit_fraction = 0.5
bullets.plates.1 = { zones = [head], armor = 1 }

[entity.coat]
item = coat
armor = coat

[item.coat]
type = miscellaneous
weight = 0
cost = 0
equip_types = outfit

[armor.coat]
bullets.hit_fraction = 1

[entity.shotgun]
item = shotgun
weapon = shotgun

[item.shotgun]
type = firearm
weight = 1
cost = 1

[weapon.shotgun]
hud = wpn_ak74_hud
gun.ammo = shell
gun.magazine_size = 2
gun.fire.rate = 60
gun.fire.modes = single
gun.bullet.speed = 100
gun.bullet.distance = 100
gun.bullet.hit_power = 0.05
gun.bullet.impulse = 1
gun.dispersion.base = 1
gun.recoil.relax_speed = 10
gun.recoil.dispersion = 0.5
gun.recoil.dispersion_increment = 0.1
gun.recoil.dispersion_fraction = 1
gun.recoil.max_vertical = 2
gun.recoil.max_horizontal = 50
gun.recoil.step_horizontal = 1
gun.recoil.is_returning = false
gun.misfire.start_condition = 0.5
gun.misfire.end_probability = 0
gun.wear.first_shot = 0

[entity.shell]
item = shell
ammo = shell

[item.shell]
type = ammo
weight = 1
cost = 1
box_size = 10

[ammo.shell]
damage_type = bullet
hit_factor = 2
pellets = 4

[entity.knife]
item = knife
weapon = knife

[item.knife]
type = firearm
weight = 1
cost = 1

[weapon.knife]
hud = wpn_ak74_hud
strike.hit = { damage_type = cut, power = 1, impulse = 1, direction = [0, 0, 1] }
strike.reach.distance = 1
";

fn read(text: &str, request: &TimeToKillRequest) -> XrfResult<TimeToKillTable> {
  TimeToKillTable::read(
    &read_definitions(&format!("{DAMAGE_TYPES}{RIFLE_DEFINITIONS}{RIFLE_HUD}{text}")),
    &TextConfigSource::new("", &[]),
    request,
  )
}

fn with_gun(weapon: &str) -> TimeToKillRequest {
  TimeToKillRequest {
    weapons: vec![EntityName::new(weapon)],
    ..TimeToKillRequest::default()
  }
}

fn count_shots(row: &TimeToKillRow, index: usize) -> [Option<u32>; 2] {
  [&row.zones[index].fewest, &row.zones[index].most].map(|shots| shots.map(|shots| shots.shots))
}

#[test]
fn weighs_each_gun_with_each_round_that_harms_on_the_weakest_and_strongest_bone_of_each_zone() {
  let table: TimeToKillTable = read(DEFINITIONS, &TimeToKillRequest::default()).expect("the table");
  let names: Vec<(&str, &str)> = table
    .rows
    .iter()
    .map(|row| (row.weapon.as_str(), row.ammo.as_str()))
    .collect();

  assert_eq!(table.target, EntityName::new("actor"), "the only actor");
  assert_eq!(
    names,
    [
      ("shotgun", "shell"),
      ("wpn_ak74", "ammo_5_45x39_fmj"),
      ("wpn_ak74", "ammo_5_45x39_ap"),
    ],
    "a knife shoots nothing"
  );

  let shotgun: &TimeToKillRow = &table.rows[0];

  assert_eq!((shotgun.pellets, shotgun.power), (4, 0.1));
  assert_eq!(
    shotgun.zones[0].fewest,
    Some(ShotsToKill {
      hits: 10,
      shots: 3,
      seconds: 2.0,
      reloads: 1,
    })
  );
  assert_eq!(count_shots(shotgun, 0), [Some(3), Some(5)], "the skull, and the jaw");
  assert_eq!(count_shots(shotgun, 1), [Some(3), None], "nothing harms the horn");
}

#[test]
fn weighs_what_the_target_wears_with_its_armor_and_its_modifiers() {
  let request: TimeToKillRequest = TimeToKillRequest {
    is_every_armor: true,
    ..with_gun("wpn_ak74")
  };
  let table: TimeToKillTable = read(DEFINITIONS, &request).expect("the table");
  let hits: Vec<(Option<&str>, Option<u32>)> = table
    .rows
    .iter()
    .filter(|row| row.ammo == EntityName::new("ammo_5_45x39_fmj"))
    .map(|row| {
      (
        row.worn.first().map(EntityName::as_str),
        row.zones[0].fewest.map(|shots| shots.hits),
      )
    })
    .collect();

  // Of 0.6, the vest keeps half, and its modifier takes 0.1 more.
  assert_eq!(
    hits,
    [(None, Some(2)), (Some("coat"), Some(2)), (Some("vest"), Some(5))]
  );

  let named: TimeToKillRequest = TimeToKillRequest {
    worn: vec![vec![EntityName::new("vest")]],
    ..with_gun("wpn_ak74")
  };

  assert_eq!(
    read(DEFINITIONS, &named).expect("the table").rows,
    table.rows[4..],
    "the same gear by its name, and no other"
  );
}

#[test]
fn weighs_a_stalker_by_the_visual_that_protects_it() {
  let count = |visual: Option<&str>| {
    let request: TimeToKillRequest = TimeToKillRequest {
      target: Some(EntityName::new("stalker")),
      visual: visual.map(String::from),
      ..with_gun("wpn_ak74")
    };

    read(DEFINITIONS, &request).expect("the table").rows[0].zones[0]
      .fewest
      .map(|shots| shots.hits)
  };

  assert_eq!((count(None), count(Some("actors\\suit"))), (Some(2), Some(7)));
}

#[test]
fn weighs_each_set_of_gear_once() {
  let request: TimeToKillRequest = TimeToKillRequest {
    worn: vec![vec![EntityName::new("vest")], Vec::new()],
    is_every_armor: true,
    ..with_gun("shotgun")
  };
  let worn: Vec<Option<String>> = read(DEFINITIONS, &request)
    .expect("the table")
    .rows
    .iter()
    .map(|row| row.worn.first().map(ToString::to_string))
    .collect();

  assert_eq!(worn, [Some(String::from("vest")), None, Some(String::from("coat"))]);
}

#[test]
fn refuses_a_name_that_is_not_there_and_gear_that_does_not_go_together() {
  let entity = |name: &str| EntityName::new(name);
  let wearing = |items: &[&str]| TimeToKillRequest {
    worn: vec![items.iter().map(|item| entity(item)).collect()],
    ..TimeToKillRequest::default()
  };

  let with_visual = |target: &str, visual: &str| TimeToKillRequest {
    target: Some(entity(target)),
    visual: Some(String::from(visual)),
    ..TimeToKillRequest::default()
  };

  for (request, message) in [
    (
      with_gun("wpn_ak47"),
      "no definition declares the weapon 'wpn_ak47'; did you mean 'wpn_ak74'?",
    ),
    (with_gun("knife"), "'knife' fires no bullets that harm"),
    (
      TimeToKillRequest {
        zones: vec![String::from("hed")],
        ..TimeToKillRequest::default()
      },
      "no definition declares the body zone 'hed'; did you mean 'head'?",
    ),
    (
      TimeToKillRequest {
        target: Some(entity("vest")),
        ..TimeToKillRequest::default()
      },
      "'vest' is no creature that takes hits",
    ),
    (
      with_visual("stalker", "suit"),
      "no definition says how the visual 'suit' protects",
    ),
    (
      with_visual("stalker", ""),
      "no definition says how the visual '' protects",
    ),
    (
      with_visual("actor", "actors\\suit"),
      "'actor' is no stalker, so no visual protects it",
    ),
    (wearing(&["shell"]), "'actor' cannot wear 'shell'"),
    (wearing(&["vest", "coat"]), "beside the rest of its gear"),
  ] {
    let error: String = read(DEFINITIONS, &request).expect_err(message).to_string();

    assert!(error.contains(message), "{error}");
  }
}

#[test]
fn writes_a_line_for_each_gun_and_round_under_what_the_target_wears() {
  let request: TimeToKillRequest = TimeToKillRequest {
    worn: vec![Vec::new(), vec![EntityName::new("vest")]],
    ..with_gun("shotgun")
  };

  assert_eq!(
    read(DEFINITIONS, &request).expect("the table").describe(),
    "\
actor, wearing nothing
weapon   ammo   power    piercing  head                             horns
shotgun  shell  4x0.100  0.000     3 in 2.00s +1r - 5 in 4.00s +2r  3 in 2.00s +1r - never

actor, wearing vest
weapon   ammo   power    piercing  head   horns
shotgun  shell  4x0.100  0.000     never  never"
  );
}

#[test]
fn a_target_dies_in_the_game_by_as_many_hits() {
  let table: TimeToKillTable = read(
    "[entity.actor]\ncreature = actor\ninventory = actor\n[creature.actor]\ntype = actor\nhealth = stalker\n\
     [creature_health.stalker]\n[creature_inventory.actor]\nmax_weight = 50\n",
    &with_gun("wpn_ak74"),
  )
  .expect("the table");
  let row: &TimeToKillRow = &table.rows[0];

  assert_eq!(row.zones[0].zone, None, "a game without zones is hit on no bone");

  let hits: u32 = row.zones[0].fewest.expect("it kills").hits;
  let mut stepper: SyncTestStepper = SyncTestStepper::new(armed_state);
  let hit = || {
    world_command(GameWorldCommand::Hit(GameHitCommand {
      creature: player_id().get_raw(),
      damage_type: String::from("bullet"),
      power: row.power,
      armor_piercing: row.armor_piercing,
      bone: None,
      attacker: None,
    }))
  };

  for _ in 1..hits {
    stepper.run([hit()], 1);
  }

  assert!(stepper.get_state().world.objects.is_alive(player_id()));
  stepper.run([hit()], 1);
  assert!(!stepper.get_state().world.objects.is_alive(player_id()));
}
