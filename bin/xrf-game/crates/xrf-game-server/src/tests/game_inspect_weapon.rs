//! Attacks of an inspected weapon.

use std::sync::Arc;

use serde_json::{Value, json};
use xrf_game_attributes::{
  AttributeModifier, AttributeRegistry, AttributeSource, CreatureAttributes, ModifierOperation, SourcedModifier,
};
use xrf_game_loop::LoopStepper;
use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry};
use xrf_game_state::GameState;
use xrf_game_state::fixtures::combat_fixtures::{
  RIFLE_DEFINITIONS, add_shooter, arm, armed_state, read_weapon_configs,
};
use xrf_game_state::fixtures::fixture_states::{STEP, player_id, record, static_data_mut};
use xrf_game_weapons::{AttackValue, WeaponAttribute, WeaponHand, WeaponHolder, WeaponModifiers};
use xrf_math::glam::Vec3;

use crate::read::game_object_reference::GameObjectReference;
use crate::read::game_read::GameRead;
use crate::read::inspect::game_inspect_object::GameInspectObject;
use crate::read::inspect::game_inspect_read::GameInspectRead;
use crate::read::inspect::game_inspect_reading::GameInspectReading;
use crate::read::inspect::game_inspect_relative::GameInspectRelative;
use crate::read::weapon::game_attack_reading::GameAttackReading;
use crate::read::weapon::game_attack_value_reading::GameAttackValueReading;

fn read(stepper: &LoopStepper<GameState>, id: ObjectId) -> GameInspectObject {
  GameInspectRead {
    target: GameObjectReference::Id(id),
  }
  .read(stepper)
  .object
  .expect("an object")
}

/// Creates a game whose difficulty has the player deal half, with a loaded rifle of the player and one of a stalker.
fn armed_game() -> (LoopStepper<GameState>, [ObjectId; 2]) {
  let mut game: GameState = armed_state();
  let stalker: ObjectId = add_shooter(&mut game);

  game.difficulty.damage_dealt = 0.5;

  let rifles: [ObjectId; 2] = [player_id(), stalker].map(|holder| {
    arm(&mut game, (holder, 30));
    game
      .get_inventory()
      .get_active_item(&game.world.objects, holder)
      .expect("the rifle in hand")
  });

  (LoopStepper::new(STEP, game), rifles)
}

#[test]
fn tells_the_whole_shot_of_a_rifle_with_what_the_difficulty_makes_of_the_players() {
  let (game, [rifle, _]) = armed_game();
  let object: GameInspectObject = read(&game, rifle);
  let lines: Vec<String> = object.describe_attacks();

  assert_eq!(
    lines[0],
    "attack: gun with ammo_5_45x39_fmj, not in use, so without its holder's dispersion"
  );
  assert_eq!(
    lines[1],
    "  weapon_hit_power 0.300, from 0.600 by ×0.5 of damage dealt (difficulty)"
  );
  assert!(lines.contains(&String::from("  range 600.000 m")), "{lines:?}");

  let reading: Value = serde_json::to_value(GameInspectReading::of(&object)).expect("serialized");

  assert_eq!(reading["attacks"].as_array().map(Vec::len), Some(1));
  assert_eq!(
    reading["attacks"][0]["values"][0]["sources"],
    json!([{
      "source": "damage_dealt",
      "item": null,
      "entity": null,
      "operation": "multiply",
      "magnitude": 0.5,
    }])
  );
}

#[test]
fn tells_a_stalkers_shot_whole_and_no_attack_of_what_is_no_weapon() {
  let (game, [_, rifle]) = armed_game();

  assert_eq!(read(&game, rifle).describe_attacks()[1], "  weapon_hit_power 0.600");

  let player: GameInspectObject = read(&game, player_id());

  assert_eq!(player.describe_attacks(), Vec::<String>::new());
  assert_eq!(
    serde_json::to_value(GameInspectReading::of(&player)).expect("serialized")["attacks"],
    Value::Null
  );
}

/// Modifiers of one worn item.
struct Worn(Vec<SourcedModifier>);

impl AttributeSource for Worn {
  fn visit_modifiers(&self, _: &ObjectRegistry, _: ObjectId, visit: &mut dyn FnMut(SourcedModifier)) {
    self.0.iter().copied().for_each(visit);
  }
}

// An attribute adds every amount before its first factor: (0.5 + 1) × 0.8.
#[test]
fn lists_what_items_add_before_their_factors_and_none_that_changes_nothing() {
  let (game, [rifle, _]) = armed_game();
  let mut registry: AttributeRegistry = AttributeRegistry::default();

  WeaponAttribute::declare_all(&mut registry);

  let worn: Worn = Worn(
    [
      (ModifierOperation::Multiply, 0.8),
      (ModifierOperation::Multiply, 1.0),
      (ModifierOperation::Add, 1.0),
    ]
    .map(|(operation, magnitude)| SourcedModifier {
      source: rifle,
      modifier: AttributeModifier {
        attribute: registry.find(WeaponAttribute::Dispersion.get_name()).expect("declared"),
        operation,
        magnitude,
      },
    })
    .to_vec(),
  );
  let reading: GameAttackValueReading = GameAttackValueReading::of_attribute(
    WeaponAttribute::Dispersion,
    &AttackValue {
      base: 0.5_f32.to_radians(),
      current: 1.2_f32.to_radians(),
      modifiers: Vec::new(),
    },
    &WeaponModifiers {
      registry: &registry,
      objects: &game.get_state().world.objects,
      worn: &worn,
      fitted_item: None,
      holder: player_id(),
      holder_row: None::<&CreatureAttributes>,
    },
    None,
  );
  let item: String = GameInspectRelative::find(&game.get_state().world.objects, rifle)
    .map(|item| format!("{} {}", item.id, item.name))
    .expect("the rifle");

  assert_eq!(
    reading.describe(),
    format!("weapon_dispersion 1.200 deg, from 0.500 by +1 of {item}, ×0.8 of {item}")
  );
}

#[test]
fn reads_a_weapon_in_a_bag_as_who_carries_the_bag_would_fire_it() {
  let read_power = |is_carried: bool| {
    let mut game: GameState = armed_state();
    let stalker: ObjectId = add_shooter(&mut game);

    game.difficulty.damage_dealt = 0.5;
    arm(&mut game, (player_id(), 30));

    let rifle: ObjectId = game
      .get_inventory()
      .get_active_item(&game.world.objects, player_id())
      .expect("the rifle in hand");
    let objects: &mut ObjectRegistry = &mut game.world.objects;
    let bag: ObjectId = objects
      .create(record(String::from("bag"), "bag", Vec3::ZERO), None)
      .expect("a free id");

    assert!(objects.transfer(rifle, Some(bag), 0));
    assert!(objects.transfer(bag, is_carried.then_some(stalker), 0));

    read(&LoopStepper::new(STEP, game), rifle).attacks[0].values[0].value
  };

  assert_eq!(read_power(true), 0.6, "the stalker's own power");
  assert_eq!(read_power(false), 0.3, "the player's, as nobody carries the bag");
}

#[test]
fn reads_the_attack_that_is_not_in_use_as_from_the_hip() {
  let (weapon, gun) = RIFLE_DEFINITIONS
    .split_once("[weapon.wpn_ak74]\n")
    .expect("the rifle's gun");
  let (gun, rest) = gun.split_once("\n\n").expect("its end");
  let mut game: GameState = armed_state();

  static_data_mut(&mut game).weapons = Arc::new(read_weapon_configs(&format!(
    "{weapon}[weapon.wpn_ak74]\n{gun}\ngun.aim_recoil.dispersion = 0.25\nsecondary = wpn_ak74_second\n\n\
     [weapon.wpn_ak74_second]\n{gun}\ngun.aim_recoil.dispersion = 0.25\n\n{rest}"
  )));
  arm(&mut game, (player_id(), 30));

  let rifle: ObjectId = game
    .get_inventory()
    .get_active_item(&game.world.objects, player_id())
    .expect("the rifle in hand");
  let mut holder: WeaponHolder = WeaponHolder::default();

  holder.dispersion.holder = 1.0_f32.to_radians();
  holder.hand = Some(WeaponHand {
    is_aiming: true,
    ..WeaponHand::new(rifle, EntityName::new("wpn_ak74"))
  });
  game.world.stores.weapons.holders.insert(player_id(), holder, 0);

  let object: GameInspectObject = read(&LoopStepper::new(STEP, game), rifle);
  let [primary, second] = object.attacks.as_slice() else {
    panic!("two attacks: {:?}", object.attacks);
  };
  let get_value = |attack: &GameAttackReading, name: &str| {
    attack
      .values
      .iter()
      .find(|value| value.name == name)
      .map(|value| format!("{:.2}", value.value))
  };

  assert_eq!((primary.is_in_use, second.is_in_use), (true, false));
  assert_eq!(get_value(primary, "weapon_dispersion").as_deref(), Some("1.50"));
  assert_eq!(get_value(second, "weapon_dispersion").as_deref(), Some("0.50"));
  assert_eq!(get_value(primary, "weapon_recoil").as_deref(), Some("0.25"));
  assert_eq!(get_value(second, "weapon_recoil").as_deref(), Some("0.50"));
}
