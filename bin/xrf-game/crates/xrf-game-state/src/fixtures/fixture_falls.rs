use xrf_game_body::fixtures::fixture_skeletons::FixtureSkeletons;
use xrf_game_collision::CreatureShapes;
use xrf_game_config::ConfigFile;
use xrf_game_loop::LoopStepper;
use xrf_game_movement::{MovementCamera, MovementMode, WalkMode, WalkStance};
use xrf_game_objects::{ObjectCreature, ObjectId, ObjectPlace, ObjectVisual, TeleportCause};
use xrf_math::glam::Vec3;

use crate::fixtures::fixture_states::{STEP, patrol_state, player_id, static_data_mut, walker_id, walking_state};
use crate::state::game_command::GameCommand;
use crate::state::game_knockdown_command::GameKnockdownCommand;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;
use crate::state::game_world_command::GameWorldCommand;

/// Where the player of a [`fall_state`] stands, within the AI map.
pub const PLAYER: Vec3 = Vec3::new(0.0, 0.0, 30.0);

/// Where its walker stands, eight metres ahead of the player.
pub const WALKER: Vec3 = Vec3::new(0.0, 0.0, 38.0);

/// Creates the patrol state on a floor, its walker and its player wearing bodies that fall.
pub fn fall_state() -> GameState {
  let mut state: GameState = patrol_state();
  let configs: ConfigFile = ConfigFile::parse(
    "system.ltx",
    "[stalker]\nph_box0_center = 0, 0.9, 0\nph_box0_size = 0.35, 0.9, 0.35\nph_mass = 80\n",
  )
  .expect("the configs");
  let eye: Vec3 = PLAYER + Vec3::Y * WalkMode::default().get_eye_height(WalkStance::Standing);

  state.level.physics = walking_state().level.physics;
  state.world.stores = GameStores::of_player(
    player_id(),
    MovementCamera::looking_at(eye, eye + Vec3::Z),
    MovementMode::Walk,
  );
  static_data_mut(&mut state).creature_shapes = CreatureShapes::read(&configs);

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
      level_vertex: None,
      ..place
    },
    TeleportCause::Pose,
  );

  state
}

/// Creates the command knocking `id` down at 3 m/s forward and 1 up.
pub fn knock_down(id: ObjectId) -> GameCommand {
  GameCommand::World(GameWorldCommand::Knockdown(GameKnockdownCommand {
    creature: id.get_raw(),
    forward: 3.0,
    up: 1.0,
  }))
}

/// Creates a stepper of a [`fall_state`] whose walker began to fall on the last tick.
pub fn fallen_stepper() -> LoopStepper<GameState> {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(STEP, fall_state());

  stepper.step([]).expect("a step");
  stepper.step([knock_down(walker_id())]).expect("a step");

  stepper
}
