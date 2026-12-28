use xray_spawn::{ClsId, SpawnId};
use xrf_error::XrfResult;
use xrf_game_contract::{MoveInput, MovementCapabilities, MovementHeading, MovementInputState, StaminaExertion};
use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry, ObjectSwitching};
use xrf_game_serialization::{StateHasher, StateSerialize};
use xrf_math::glam::Vec3;
use xrf_physics::PhysicsWorld;

use crate::camera::movement_camera::MovementCamera;
use crate::character_body::CharacterBody;
use crate::collision::collision_materials::CollisionMaterials;
use crate::event::movement_event::MovementEvent;
use crate::event::mover_event::MoverEvent;
use crate::input::movement_input::MovementInput;
use crate::input::movement_sprint::MovementSprint;
use crate::ladder::movement_ladder::MovementLadder;
use crate::mode::movement_footing::MovementFooting;
use crate::mode::movement_mode::MovementMode;
use crate::mode::movement_modes::MovementModes;
use crate::mode::walk_state::WalkState;
use crate::movement::Movement;
use crate::movement_config::MovementConfig;
use crate::movement_context::MovementContext;
use crate::mover::Mover;

/// Command to the player's mover, routed as in the game: input and heading to the controller, a pose and the noclip
/// toggle to the mover.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum TestCommand {
  Input(MovementInput),
  Face(MovementHeading),
  /// Places the camera, with a walking actor under it.
  Pose(MovementCamera),
  /// Toggles between walking and flying.
  Noclip,
}

/// Player's mover and body, with its controller's input and its settings.
#[derive(Clone, Debug, PartialEq, StateSerialize)]
pub(crate) struct TestMover {
  #[state(transient = "the movement config, static data the game never saves or digests")]
  pub config: MovementConfig,
  pub mover: Mover,
  pub body: CharacterBody,
  pub input: MovementInputState,
  pub heading: MovementHeading,
}

/// Inputs of a step beyond the mover's own rows.
pub(crate) struct TestWorld<'a> {
  pub physics: &'a mut PhysicsWorld,
  pub ladders: &'a [MovementLadder],
  pub objects: &'a mut ObjectRegistry,
  /// Yaw and pitch of the eye past the controller's heading, as from recoil.
  pub look: MovementHeading,
  pub capabilities: MovementCapabilities,
  pub time_factor: f32,
  pub events: &'a mut Vec<MovementEvent>,
}

impl TestMover {
  /// Creates the player's mover in `mode` with `modes` settings, its eye at `camera` facing the controller's heading.
  pub(crate) fn new(camera: MovementCamera, mode: MovementMode, modes: MovementModes) -> Self {
    Self {
      config: MovementConfig {
        modes,
        materials: CollisionMaterials::default(),
      },
      mover: Mover::new(mode),
      body: CharacterBody::new(camera),
      input: MovementInputState::default(),
      heading: camera.get_heading(),
    }
  }

  /// Returns the mover with the crash effects of `materials`.
  pub(crate) fn with_materials(self, materials: CollisionMaterials) -> Self {
    Self {
      config: MovementConfig {
        materials,
        ..self.config
      },
      ..self
    }
  }

  /// Applies `command` as the game routes it.
  pub(crate) fn apply(&mut self, command: TestCommand) {
    match command {
      TestCommand::Input(input) => self.input.apply(input.kind),
      TestCommand::Face(heading) => self.heading = heading,
      TestCommand::Pose(camera) => {
        self.heading = camera.get_heading();
        self
          .body
          .stand(camera, self.mover.get_mode(), &self.config)
          .expect("a pose inside the physics world");
      }
      TestCommand::Noclip => self
        .mover
        .toggle_mode(&self.body, &self.config)
        .expect("a walk inside the physics world"),
    }
  }

  /// Steps the player's mover over `world` and returns its exertion.
  pub(crate) fn step(&mut self, time: &LoopTime, world: TestWorld<'_>) -> XrfResult<StaminaExertion> {
    let TestWorld {
      physics,
      ladders,
      objects,
      look,
      capabilities,
      time_factor,
      events,
    } = world;
    let mut exertion: StaminaExertion = StaminaExertion::of_creature(player_id());
    let mut told: Vec<MoverEvent> = Vec::new();

    Movement::step(
      time,
      MovementContext {
        config: &self.config,
        id: player_id(),
        mover: &mut self.mover,
        body: Some(&mut self.body),
        input: &MoveInput::Keys(self.input),
        heading: self.heading.turned(look.yaw, look.pitch),
        capabilities,
        physics,
        ladders,
        character: None,
        floor: None,
        objects,
        time_factor,
        events: &mut told,
        exertion: &mut exertion,
      },
    )?;
    events.extend(told.into_iter().map(|told| told.event));

    Ok(exertion)
  }

  /// Moves into another level, standing at `feet` and facing `heading`.
  pub(crate) fn enter_level(&mut self, feet: Vec3, heading: MovementHeading) {
    self.heading = heading;
    self.body.enter_level(&self.config, feet, heading);
  }

  pub(crate) fn get_camera(&self) -> &MovementCamera {
    self.body.get_camera()
  }

  pub(crate) fn get_heading(&self) -> MovementHeading {
    self.heading
  }

  pub(crate) fn get_input(&self) -> &MovementInputState {
    &self.input
  }

  pub(crate) fn get_sprint(&self) -> MovementSprint {
    self.body.get_sprint()
  }

  pub(crate) fn get_mode(&self) -> MovementMode {
    self.mover.get_mode()
  }

  pub(crate) fn get_walk(&self) -> &WalkState {
    self.body.get_walk()
  }

  pub(crate) fn get_footing(&self) -> Option<MovementFooting> {
    self.body.get_footing()
  }

  pub(crate) fn get_feet(&self) -> Vec3 {
    self.body.get_feet()
  }
}

/// Returns the player's id in `objects()`.
pub(crate) fn player_id() -> ObjectId {
  ObjectId::of_index(0)
}

/// Creates a registry with a new game's player record at the origin, at `player_id()`.
pub(crate) fn objects() -> ObjectRegistry {
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let player: Option<ObjectId> = objects.create(
    ObjectRecord {
      section: String::from("actor"),
      name: String::from("actor"),
      class: ClsId::SActor,
      position: Vec3::ZERO,
      direction: Vec3::ZERO,
      game_vertex: None,
      level_vertex: None,
      story_id: None,
      spawn_id: SpawnId(0),
      switching: ObjectSwitching::ByDistance,
    },
    None,
  );

  assert_eq!(player, Some(player_id()));

  objects
}

/// Named value change for digest tests.
pub(crate) struct DigestChange<T> {
  name: &'static str,
  change: fn(&mut T),
}

impl<T> DigestChange<T> {
  pub(crate) fn new(name: &'static str, change: fn(&mut T)) -> Self {
    Self { name, change }
  }
}

/// Asserts that each change of `base` changes its digest.
pub(crate) fn assert_each_change_digests_apart<T: StateSerialize + Clone>(base: &T, changes: &[DigestChange<T>]) {
  let digest: u64 = StateHasher::hash_of(base);

  for DigestChange { name, change } in changes {
    let mut changed: T = base.clone();

    change(&mut changed);

    assert_ne!(
      StateHasher::hash_of(&changed),
      digest,
      "a change of {name} moves no digest"
    );
  }
}

/// Returns the player's position in `objects`.
pub(crate) fn player_position(objects: &ObjectRegistry) -> Vec3 {
  objects.get_place(player_id()).expect("the player's place").position
}
