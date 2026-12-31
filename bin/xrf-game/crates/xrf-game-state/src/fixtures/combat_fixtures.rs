//! Armed test game with a rifle, its two ammo types and stalkers to shoot at the player, shared by the combat and
//! script tests.

use std::sync::Arc;

use xrf_game_attributes::AttributeRegistry;
use xrf_game_behaviour::AttackOrder;
use xrf_game_body::fixtures::fixture_skeletons::FixtureSkeletons;
use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_contract::ItemType;
use xrf_game_graph::GraphVertexId;
use xrf_game_health::{HealthConfigs, RankImmunity};
use xrf_game_inventory::{InventoryConfig, ItemDefinition, ItemDefinitions, SlotId};
use xrf_game_objects::{
  EntityName, ObjectCreature, ObjectId, ObjectPlace, ObjectRecord, ObjectVisual, ObjectWeapon, TeleportCause,
};
use xrf_game_weapons::{HandsMotion, HandsMotions, WeaponConfigs};
use xrf_math::glam::Vec3;

use crate::fixtures::definition_fixtures::{DAMAGE_TYPES, read_definitions};
use crate::fixtures::fixture_states::{
  LEVEL, PRIMARY_SLOT, create_item, edit_inventory, fixture_visuals, player_id, record, state, static_data_mut,
  walking_state, world_command,
};
use crate::fixtures::sync_test_stepper::SyncTestStepper;
use crate::fixtures::weapon_definition_fixtures::read_weapon_definitions;
use crate::spawn::game_definitions::GameDefinitions;
use crate::state::game_attack_command::GameAttackCommand;
use crate::state::game_event::GameEvent;
use crate::state::game_state::GameState;
use crate::state::game_static_data::GameStaticData;
use crate::state::game_world_command::GameWorldCommand;

/// Entities of a rifle and its two ammo types.
const SYSTEM: &str = "\
[wpn_ak74]
class = WP_AK74

[ammo_5.45x39_fmj]

[ammo_5.45x39_ap]
";

/// Entities of the fixtures' player and stalkers, which take every hit whole, and the zone of their heads.
pub const STALKER_DEFINITIONS: &str = "\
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

[creature_health.stalker]

[body_zone.head]
bones = head

[creature_inventory.actor]
max_weight = 50
";

/// Rifle firing 600 rounds a minute with the sound [`SHOT`], and its two ammo types, with their entities and items for
/// a `system.ltx` with their sections. Its HUD is [`RIFLE_HUD`] or a test's own.
pub const RIFLE_DEFINITIONS: &str = "\
[entity.wpn_ak74]
item = wpn_ak74
weapon = wpn_ak74

[entity.ammo_5_45x39_fmj]
item = ammo_5_45x39_fmj
ammo = ammo_5_45x39_fmj

[entity.ammo_5_45x39_ap]
item = ammo_5_45x39_ap
ammo = ammo_5_45x39_ap

[item.wpn_ak74]
type = firearm
weight = 3
cost = 1

[item.ammo_5_45x39_fmj]
type = ammo
weight = 0.3
cost = 1
box_size = 30

[item.ammo_5_45x39_ap]
type = ammo
weight = 0.3
cost = 1
box_size = 30

[weapon.wpn_ak74]
gun.ammo = ammo_5_45x39_fmj, ammo_5_45x39_ap
gun.magazine_size = 30
gun.fire.rate = 600
gun.fire.modes = single, automatic
gun.bullet.speed = 900
gun.bullet.distance = 600
gun.bullet.hit_power = 0.6
gun.bullet.impulse = 120
gun.dispersion.base = 0.5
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
hud = wpn_ak74_hud
sounds.shot = ak74_shot

[entity.suppressor]
weapon_attachment = suppressor

[weapon_attachment.suppressor]
is_suppressing = true

[ammo.ammo_5_45x39_fmj]
damage_type = bullet
wear_factor = 1

[ammo.ammo_5_45x39_ap]
damage_type = bullet
wear_factor = 1
";

/// HUD of the rifle, whose hands draw it in half a second.
pub const RIFLE_HUD: &str = "
[weapon_hud.wpn_ak74_hud]
visual = weapons\\wpn_ak74_hud
motions.idle.motion = hand_idle
motions.shot.motion = hand_shoot
motions.draw.motion = hand_draw
motions.holster.motion = hand_hide
motions.reload.motion = hand_reload
";

/// Sound of the rifle's shots, which no creature hears until a test gives it a range.
#[cfg(test)]
pub(crate) const SHOT: &str = "ak74_shot";

/// Ticks to run an attack: a draw, then six pulls.
pub(crate) const ATTACK_TICKS: u64 = 60 + 6 * AttackOrder::PERIOD;

/// Gives `configs` the attributes, damage types, creatures and armour of `definitions`, with every rank taking hits
/// whole.
pub fn set_health(configs: &mut GameStaticData, definitions: &GameDefinitions) {
  configs.attributes = definitions.attributes.clone();
  configs.damage_types = Arc::clone(&definitions.damage_types);
  configs.body_zones = Arc::clone(&definitions.body_zones);
  configs.health = HealthConfigs::new(
    definitions.damage_types.get_rules(&configs.attributes),
    Arc::clone(&definitions.creatures.healths),
    Arc::clone(&definitions.creatures.visuals),
    RankImmunity::default(),
    Arc::clone(&definitions.armors),
  );
}

/// Gives `configs` the items, slots, creature inventories and loadouts of `definitions`.
pub fn set_inventory(configs: &mut GameStaticData, definitions: &GameDefinitions) {
  configs.inventory = InventoryConfig {
    slots: Arc::clone(&definitions.slots),
    creatures: Arc::clone(&definitions.creatures.inventories),
    loadouts: Arc::clone(&definitions.creatures.loadouts),
  };
  configs.items = Arc::clone(&definitions.items);
}

/// Creates the armed test game: the rifle's configs and items, the fixture's skeletons and the stalker's health.
///
/// The player is a creature at full health with the fixture's visual, standing unturned at the origin.
pub fn armed_state() -> GameState {
  arm_game(state())
}

/// Creates the game of [`armed_state`] with the player on foot on the walking state's floor.
pub fn armed_walking_state() -> GameState {
  arm_game(walking_state())
}

/// Reads the firearms and rounds of `definitions`, [`RIFLE_DEFINITIONS`] or a variant, with the rifle's HUD.
pub fn read_weapon_configs(definitions: &str) -> WeaponConfigs {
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
    (
      String::from("hand_throw"),
      HandsMotion {
        marks: vec![(String::from("throw"), 0.2)],
        ..motion(0.5, true)
      },
    ),
  ]);

  WeaponConfigs::read(
    &system,
    &read_weapon_definitions(&system, &format!("{definitions}{RIFLE_HUD}")),
    "actor",
    &hands,
    &mut ConfigIssues::default(),
  )
}

/// Arms `game` as [`armed_state`] describes.
fn arm_game(mut game: GameState) -> GameState {
  let rifle: ItemDefinition = ItemDefinition {
    weight: 3.0,
    ..create_item(ItemType::Firearm, PRIMARY_SLOT)
  };
  let ammo: ItemDefinition = ItemDefinition {
    weight: 0.3,
    box_size: Some(30),
    ..ItemDefinition::new(ItemType::Ammo)
  };
  let player: ObjectId = player_id();

  let configs: &mut GameStaticData = static_data_mut(&mut game);

  configs.weapons = Arc::new(read_weapon_configs(RIFLE_DEFINITIONS));
  set_health(
    configs,
    &read_definitions(&format!("{DAMAGE_TYPES}{STALKER_DEFINITIONS}")),
  );
  configs.items = Arc::new(
    ItemDefinitions::new(
      [
        (EntityName::new("wpn_ak74"), rifle),
        (EntityName::new("ammo_5.45x39_fmj"), ammo.clone()),
        (EntityName::new("ammo_5.45x39_ap"), ammo),
      ],
      &AttributeRegistry::default(),
    )
    .with_ammo_classes(
      &EntityName::new("wpn_ak74"),
      vec![EntityName::new("ammo_5.45x39_fmj"), EntityName::new("ammo_5.45x39_ap")],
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
      level: Some(*LEVEL),
      game_vertex: Some(GraphVertexId::of_index(0)),
    },
    TeleportCause::Pose,
  );
  game.world.objects.bring_online(player, 0);

  game
}

/// Gives `owner` the rifle in hand, loaded with `rounds`.
pub fn arm(game: &mut GameState, (owner, rounds): (ObjectId, u16)) {
  let (mut inventory, objects) = edit_inventory(game);
  let rifle: ObjectId = inventory
    .give(objects, owner, &EntityName::new("wpn_ak74"))
    .expect("given");

  game
    .world
    .objects
    .set_weapon(rifle, ObjectWeapon { rounds, ammo_type: 0 });

  // The player equips what it is given; a stalker does not by itself.
  if game.get_inventory().get_active_slot_name(owner) != Some(PRIMARY_SLOT) {
    let primary: Option<SlotId> = game.static_data.inventory.slots.find(PRIMARY_SLOT);
    let (mut inventory, objects) = edit_inventory(game);

    inventory
      .activate(objects, owner, primary.as_slice())
      .expect("the rifle in hand");
  }
}

/// Adds an online stalker at full health, 4 m from the player, and returns its id. Its eye looks at the player's chest
/// through the fixture's spine box, 1 m up and 1 m ahead of the player's feet.
pub fn add_shooter(game: &mut GameState) -> ObjectId {
  add_shooter_at(game, 0.0)
}

/// Adds a stalker as [`add_shooter`] does, `aside` metres to the side, and returns its id.
pub(crate) fn add_shooter_at(game: &mut GameState, aside: f32) -> ObjectId {
  let stalker: ObjectId = game
    .world
    .objects
    .create(
      ObjectRecord {
        direction: Vec3::ZERO,
        ..record(String::from("shooter"), "stalker", Vec3::new(aside, -1.5, 4.0))
      },
      Some(*LEVEL),
    )
    .expect("a free id");

  game.world.objects.set_creature(stalker, ObjectCreature { health: 1.0 });
  game.world.objects.bring_online(stalker, 0);

  stalker
}

/// Orders `stalker` to attack the player, runs the attack's ticks and returns its events.
pub fn attack(stepper: &mut SyncTestStepper, stalker: ObjectId) -> Vec<GameEvent> {
  stepper.run(
    [world_command(GameWorldCommand::Attack(GameAttackCommand {
      attacker: stalker.get_raw(),
      target: Some(player_id().get_raw()),
    }))],
    ATTACK_TICKS,
  )
}
