//! Strikes with a knife: whose body and bone they meet, and the health that they take.

use std::sync::Arc;

use xrf_game_attributes::AttributeRegistry;
use xrf_game_behaviour::AttackOrder;
use xrf_game_body::fixtures::fixture_skeletons::FixtureSkeletons;
use xrf_game_contract::{ItemType, WeaponCommand};
use xrf_game_graph::GraphVertexId;
use xrf_game_health::CreatureDamage;
use xrf_game_inventory::{ItemDefinition, ItemDefinitions, SlotId};
use xrf_game_loop::LoopModelRead;
use xrf_game_movement::{MovementCamera, MovementMode, WalkMode, WalkStance};
use xrf_game_objects::{EntityName, ObjectId, ObjectPlace, ObjectVisual, ObjectWeapon, TeleportCause};
use xrf_game_weapons::WeaponState;
use xrf_math::glam::Vec3;

use crate::fixtures::combat_fixtures::{RIFLE_DEFINITIONS, add_shooter_at, armed_walking_state, read_weapon_configs};
use crate::fixtures::fixture_states::{
  LEVEL, PRIMARY_SLOT, create_item, edit_inventory, player_control, player_id, static_data_mut, world_command,
};
use crate::fixtures::sync_test_stepper::SyncTestStepper;
use crate::model::weapon::game_weapon_model::GameWeaponModel;
use crate::model::weapon::game_weapon_model_read::GameWeaponModelRead;
use crate::state::game_attack_command::GameAttackCommand;
use crate::state::game_command::GameCommand;
use crate::state::game_control::GameControl;
use crate::state::game_event::GameEvent;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;
use crate::state::game_world_command::GameWorldCommand;

const KNIFE: &str = "wpn_knife";

const KNIFE_DEFINITIONS: &str = "\
[entity.wpn_knife]\nitem = wpn_knife\nweapon = wpn_knife\n\
[item.wpn_knife]\ntype = knife\nweight = 0.3\ncost = 1\n\
[weapon.wpn_knife]\nhud = wpn_knife_hud\nstrike.hit.damage_type = bullet\nstrike.hit.power = 0.4\n\
strike.hit.impulse = 10\nstrike.hit.direction = 0, 0, 1\nstrike.reach.distance = 6\nstrike.max_targets = 2\n\
strike.next_target_share = 0.5\n\
[weapon_hud.wpn_knife_hud]\nvisual = hud\nmotions.idle.motion = hand_idle\nmotions.draw.motion = hand_draw\n\
motions.holster.motion = hand_hide\nmotions.strike.motion = hand_throw\n";

/// Creates a game whose player holds a knife and looks at the body of a stalker, with another at its side, and returns
/// the two.
fn knife_state() -> (GameState, [ObjectId; 2]) {
  let mut state: GameState = armed_walking_state();
  let eye: Vec3 = Vec3::Y * WalkMode::default().get_eye_height(WalkStance::Standing);
  let data = static_data_mut(&mut state);

  data.weapons = Arc::new(read_weapon_configs(&format!("{RIFLE_DEFINITIONS}{KNIFE_DEFINITIONS}")));
  data.items = Arc::new(ItemDefinitions::new(
    [(
      EntityName::new(KNIFE),
      ItemDefinition {
        weight: 0.3,
        ..create_item(ItemType::Knife, PRIMARY_SLOT)
      },
    )],
    &AttributeRegistry::default(),
  ));

  // The box of the fixture's spine is a metre up and a metre ahead of the feet.
  state.world.stores = GameStores::of_player(
    player_id(),
    MovementCamera::looking_at(eye, Vec3::new(0.0, 1.0, 4.0)),
    MovementMode::Walk,
  );

  let stalkers: [ObjectId; 2] = [0.0, 1.0].map(|aside| {
    let stalker: ObjectId = add_shooter_at(&mut state, aside);

    state.world.objects.set_visual(
      stalker,
      ObjectVisual::of_name(FixtureSkeletons::VISUAL).expect("a visual"),
    );
    state.world.objects.teleport_to(
      stalker,
      ObjectPlace {
        position: Vec3::new(aside, 0.0, 3.0),
        direction: Vec3::ZERO,
        level: Some(*LEVEL),
        game_vertex: Some(GraphVertexId::of_index(0)),
      },
      TeleportCause::Pose,
    );

    stalker
  });

  let (mut inventory, objects) = edit_inventory(&mut state);

  inventory
    .give(objects, player_id(), &EntityName::new(KNIFE))
    .expect("given, and taken in hand");

  (state, stalkers)
}

#[test]
fn a_knife_hurts_the_body_ahead_and_the_next_for_less_naming_the_knife_and_the_bone() {
  let (mut stepper, [ahead, aside]): (SyncTestStepper, [ObjectId; 2]) = SyncTestStepper::new_with(knife_state);

  stepper.run([], 60);

  let shown: GameWeaponModel = GameWeaponModelRead
    .build(stepper.get_state())
    .expect("the knife in hand");

  assert_eq!((shown.fire_mode, shown.magazine_size, shown.ammo), (None, 0, None));

  let events: Vec<GameEvent> = stepper.run(
    [player_control(GameControl::Weapon(WeaponCommand::Fire {
      is_down: true,
    }))],
    60,
  );
  let damages: Vec<&CreatureDamage> = events
    .iter()
    .filter_map(|event| match event {
      GameEvent::Damage(damage) => Some(damage),
      _ => None,
    })
    .collect();
  let state: &GameState = stepper.get_state();

  assert_eq!(
    damages.iter().map(|damage| damage.hit.target).collect::<Vec<_>>(),
    [ahead, aside],
    "one press strikes each once"
  );

  for damage in &damages {
    assert_eq!(damage.hit.owner, player_id());
    assert_eq!(damage.hit.bone.as_deref(), Some("spine"));

    let weapon: ObjectId = damage.hit.weapon.expect("the knife");

    assert_eq!(state.world.objects.get_entity(weapon), Some(&EntityName::new(KNIFE)));
  }

  assert_eq!((damages[0].hit.power, damages[1].hit.power), (0.4, 0.2));
  assert_eq!((damages[0].hit.impulse, damages[1].hit.impulse), (10.0, 5.0));
}

/// The controller of an attack knows no reach, so it leaves a knife alone, also with rounds in its row.
#[test]
fn an_attacker_with_a_knife_alone_does_not_strike() {
  let (mut stepper, [attacker, _]): (SyncTestStepper, [ObjectId; 2]) = SyncTestStepper::new_with(|| {
    let (mut state, stalkers): (GameState, [ObjectId; 2]) = knife_state();
    let slot: Option<SlotId> = state.static_data.inventory.slots.find(PRIMARY_SLOT);
    let (mut inventory, objects) = edit_inventory(&mut state);
    let knife: ObjectId = inventory
      .give(objects, stalkers[0], &EntityName::new(KNIFE))
      .expect("given");

    inventory
      .activate(objects, stalkers[0], slot.as_slice())
      .expect("the knife in hand");

    objects.set_weapon(
      knife,
      ObjectWeapon {
        rounds: 1,
        ammo_type: 0,
      },
    );

    (state, stalkers)
  });
  let order: GameCommand = world_command(GameWorldCommand::Attack(GameAttackCommand {
    attacker: attacker.get_raw(),
    target: Some(player_id().get_raw()),
  }));
  let events: Vec<GameEvent> = stepper.run([order], 2 * AttackOrder::PERIOD);

  assert!(!events.iter().any(|event| matches!(event, GameEvent::Damage(_))));
  assert_eq!(
    stepper
      .get_state()
      .world
      .stores
      .weapons
      .holders
      .get(attacker)
      .and_then(|holder| holder.hand.as_ref())
      .map(|hand| hand.state),
    Some(WeaponState::Idle)
  );
}
