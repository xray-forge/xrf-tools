use std::sync::Arc;

use xrf_game_body::fixtures::fixture_skeletons::FixtureSkeletons;
use xrf_game_collision::CreatureShapes;
use xrf_game_objects::{ObjectCreature, ObjectId, ObjectPlace, ObjectVisual, TeleportCause};
use xrf_game_script::GameActionCommand;
use xrf_math::glam::Vec3;

use crate::fixtures::definition_fixtures::read_definitions;
use crate::fixtures::fixture_states::{
  patrol_state, player_id, stand_player, static_data_mut, walker_id, walking_state, world_command,
};
use crate::fixtures::sync_test_stepper::SyncTestStepper;
use crate::state::game_command::GameCommand;
use crate::state::game_state::GameState;
use crate::state::game_world_command::GameWorldCommand;

/// Place of the player in [`fall_state`], within the mesh.
pub const PLAYER: Vec3 = Vec3::new(0.0, 0.0, 30.0);

/// Place of the walker, eight metres ahead of the player.
pub const WALKER: Vec3 = Vec3::new(0.0, 0.0, 38.0);

/// Creates the shapes the player and stalkers fall with, 1.8 m tall and 80 kg.
///
/// # Panics
///
/// Panics when the shapes cannot be read.
pub fn creature_shapes() -> Arc<CreatureShapes> {
  read_definitions(
    "[entity.stalker]\ncreature = stalker\n[entity.actor]\ncreature = actor\ninventory = actor\n\
     [creature_inventory.actor]\nmax_weight = 50\n\
     [creature.stalker]\ntype = stalker\nbody = stalker\n[creature.actor]\ntype = actor\nbody = stalker\n\
     [creature_body.stalker]\nheight = 1.8\nradius = 0.35\nmass = 80\n",
  )
  .creatures
  .shapes
}

/// Creates the patrol state on a floor, with a walker and a player whose bodies can fall.
pub fn fall_state() -> GameState {
  let mut state: GameState = patrol_state();

  state.level.physics = walking_state().level.physics;
  stand_player(&mut state, PLAYER);
  static_data_mut(&mut state).creature_shapes = creature_shapes();

  for id in [walker_id(), player_id()] {
    let visual: ObjectVisual = ObjectVisual::of_name(FixtureSkeletons::VISUAL).expect("a visual");

    state.world.objects.set_visual(id, visual);
    state.world.objects.set_creature(id, ObjectCreature { health: 1.0 });
    state.world.objects.bring_online(id, 0);
  }

  let place: ObjectPlace = state.world.objects.get_place(walker_id()).expect("a place");

  state.world.objects.teleport_to(
    walker_id(),
    ObjectPlace {
      position: WALKER,
      ..place
    },
    TeleportCause::Pose,
  );

  state
}

/// Creates the command that knocks `id` down at 3 m/s forward and 1 m/s up.
pub fn knock_down(id: ObjectId) -> GameCommand {
  throw("knock_down", id, 3.0, 1.0)
}

/// Creates the command that launches `id` at `forward` and `up` m/s.
pub fn launch(id: ObjectId, forward: f32, up: f32) -> GameCommand {
  throw("launch", id, forward, up)
}

fn throw(action: &str, id: ObjectId, forward: f32, up: f32) -> GameCommand {
  world_command(GameWorldCommand::RunAction(
    GameActionCommand::new(action)
      .with_object(id.get_raw())
      .with_parameter("velocity", format!("0, {up}, {forward}"))
      .with_parameter("space", "local"),
  ))
}

/// Creates a stepper of a [`fall_state`] whose walker began to fall on the last tick.
pub fn fallen_stepper() -> SyncTestStepper {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(fall_state);

  stepper.step([]);
  stepper.step([knock_down(walker_id())]);

  stepper
}
