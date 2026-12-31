//! Grenades thrown from the hand: what flies, how fast, and what the hand holds next.

use std::sync::Arc;

use xrf_game_attributes::AttributeRegistry;
use xrf_game_contract::{ItemType, MovementAction, WeaponCommand};
use xrf_game_inventory::{ItemDefinition, ItemDefinitions, SlotDefinition, SlotDefinitions, SlotId};
use xrf_game_loop::LoopState;
use xrf_game_movement::Mover;
use xrf_game_objects::{EntityName, ObjectId};
use xrf_math::glam::Vec3;

use crate::fixtures::combat_fixtures::{RIFLE_DEFINITIONS, arm, armed_walking_state, read_weapon_configs};
use crate::fixtures::definition_fixtures::{DAMAGE_TYPES, read_definitions};
use crate::fixtures::fixture_states::{
  PRIMARY_SLOT, create_item, edit_inventory, player_control, player_id, press as press_key, static_data_mut,
};
use crate::fixtures::sync_test_stepper::SyncTestStepper;
use crate::spawn::game_definitions::GameDefinitions;
use crate::state::game_control::GameControl;
use crate::state::game_flight::GameFlight;
use crate::state::game_state::GameState;

const GRENADE: &str = "grenade_f1";

/// Slot of the grenades, whose next one follows the one thrown.
const GRENADE_SLOT: &str = "sidearm";

const GRENADE_DEFINITIONS: &str = "\
[entity.grenade_f1]\nitem = grenade_f1\nweapon = grenade_f1\nprojectile = grenade_f1\n\
[item.grenade_f1]\ntype = grenade\nweight = 0.3\ncost = 1\n\
[projectile.grenade_f1]\nradius = 0.05\nfuse.time = 2.5\n\
[weapon.grenade_f1]\nhud = grenade_f1_hud\nthrow.speed = 15\nthrow.charge.start_speed = 5\n\
throw.charge.full_speed = 20\nthrow.charge.time = 1\n\
[weapon_hud.grenade_f1_hud]\nvisual = hud\nmotions.idle.motion = hand_idle\nmotions.draw.motion = hand_draw\n\
motions.holster.motion = hand_hide\nmotions.throw.motion = hand_throw\n";

/// Creates a game whose player held a rifle and then took the first of two grenades in hand.
fn throwing_state() -> GameState {
  let mut state: GameState = armed_walking_state();
  let definitions: GameDefinitions = read_definitions(&format!("{DAMAGE_TYPES}{GRENADE_DEFINITIONS}"));
  let data = static_data_mut(&mut state);
  let create = |r#type: ItemType, slot: &str| -> ItemDefinition {
    ItemDefinition {
      weight: 1.0,
      ..create_item(r#type, slot)
    }
  };

  data.inventory.slots = Arc::new(SlotDefinitions::new(
    data
      .inventory
      .slots
      .iter()
      .filter_map(|(id, slot)| {
        let name: &str = data.inventory.slots.get_name(id)?;

        Some((
          String::from(name),
          SlotDefinition {
            is_refilled: name == GRENADE_SLOT,
            ..slot.clone()
          },
        ))
      })
      .collect(),
  ));
  data.weapons = Arc::new(read_weapon_configs(&format!(
    "{RIFLE_DEFINITIONS}{GRENADE_DEFINITIONS}"
  )));
  data.projectiles = definitions.projectiles;
  data.items = Arc::new(ItemDefinitions::new(
    [
      (EntityName::new("wpn_ak74"), create(ItemType::Firearm, PRIMARY_SLOT)),
      (EntityName::new(GRENADE), create(ItemType::Grenade, GRENADE_SLOT)),
    ],
    &AttributeRegistry::default(),
  ));
  arm(&mut state, (player_id(), 30));

  let slot: Option<SlotId> = state.static_data.inventory.slots.find(GRENADE_SLOT);
  let (mut inventory, objects) = edit_inventory(&mut state);

  for _ in 0..2 {
    inventory
      .give(objects, player_id(), &EntityName::new(GRENADE))
      .expect("given");
  }

  inventory
    .activate(objects, player_id(), slot.as_slice())
    .expect("a grenade in hand");

  state
}

fn press(stepper: &mut SyncTestStepper, command: WeaponCommand, ticks: u64) {
  stepper.run([player_control(GameControl::Weapon(command))], ticks);
}

fn list_flights(stepper: &SyncTestStepper) -> Vec<GameFlight> {
  stepper.get_state().get_frame().flights
}

fn get_held(stepper: &SyncTestStepper) -> Option<String> {
  let state: &GameState = stepper.get_state();
  let item: ObjectId = state
    .get_inventory()
    .get_active_item(&state.world.objects, player_id())?;

  state.world.objects.get_entity(item).map(ToString::to_string)
}

#[test]
fn a_grenade_thrown_flies_from_the_player_and_the_next_then_the_rifle_is_in_hand() {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(throwing_state);

  stepper.run([], 60);
  assert_eq!(get_held(&stepper).as_deref(), Some(GRENADE));

  press(&mut stepper, WeaponCommand::Fire { is_down: true }, 60);

  let flights: Vec<GameFlight> = list_flights(&stepper);

  assert_eq!(flights.len(), 1);
  assert_eq!((flights[0].entity.as_str(), flights[0].weapon), (GRENADE, None));
  assert_eq!(get_held(&stepper).as_deref(), Some(GRENADE), "the next of the slot");

  stepper.run([], 60);
  press(&mut stepper, WeaponCommand::Fire { is_down: true }, 60);
  assert_eq!(
    stepper.get_state().world.stores.projectiles.iter().count(),
    2,
    "the first still lies there"
  );
  assert_eq!(get_held(&stepper).as_deref(), Some("wpn_ak74"), "none is left");
}

#[test]
fn a_throw_held_back_tells_how_far_it_is_charged() {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(throwing_state);
  let get_charge = |stepper: &SyncTestStepper| -> Option<f32> {
    stepper
      .get_state()
      .get_frame()
      .hand
      .as_ref()
      .and_then(|hand| hand.throw_charge)
  };

  stepper.run([], 60);
  assert_eq!(get_charge(&stepper), None);
  press(&mut stepper, WeaponCommand::Aim { is_down: true }, 5);

  let early: f32 = get_charge(&stepper).expect("a throw held back");

  stepper.run([], 120);
  assert!(early < 0.5, "{early}");
  assert_eq!(get_charge(&stepper), Some(1.0));

  press(&mut stepper, WeaponCommand::ReleaseAll, 5);
  assert_eq!(get_charge(&stepper), None);
  assert!(list_flights(&stepper).is_empty(), "the pin is back");
}

#[test]
fn a_grenade_thrown_on_the_move_has_the_speed_of_who_throws_it_too() {
  let throw = |is_walking: bool| -> (Vec3, Vec3) {
    let mut stepper: SyncTestStepper = SyncTestStepper::new(throwing_state);

    stepper.run(is_walking.then(|| press_key(MovementAction::Forward, true)), 100);
    press(&mut stepper, WeaponCommand::Fire { is_down: true }, 1);

    for _ in 0..60 {
      if list_flights(&stepper).is_empty() {
        stepper.step([]);
      }
    }

    let mover: &Mover = stepper
      .get_state()
      .world
      .stores
      .movers
      .get(player_id())
      .expect("the player's mover");

    (list_flights(&stepper)[0].velocity, mover.get_velocity())
  };
  let (standing, _) = throw(false);
  let (walking, carried) = throw(true);

  assert!(carried.length() > 0.5, "{carried}");
  assert!(
    (walking - standing).abs_diff_eq(carried, 0.05),
    "{walking} {standing} {carried}"
  );
}
