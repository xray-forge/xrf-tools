use std::sync::Arc;
use std::time::Duration;

use xray_spawn::ClsId;
use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectCreature, ObjectId, ObjectPlace, ObjectRegistry};
use xrf_game_world::{Online, Persistent, Store};
use xrf_math::glam::{Quat, Vec3};
use xrf_physics::{
  CharacterControllerSettings, JointRange, ObstaclePart, ObstaclePlace, PhysicsWorld, RagdollPart, RagdollShape,
  RigidBodyState, StillBody,
};

use crate::character_body::CharacterBody;
use crate::event::mover_event::MoverEvent;
use crate::knockdown::knockdown_bodies::KnockdownBodies;
use crate::knockdown::knockdown_context::KnockdownContext;
use crate::knockdown::knockdowns::Knockdowns;
use crate::knockdown::stand::get_up::GetUp;
use crate::knockdown::state::knockdown::Knockdown;
use crate::mode::movement_mode::MovementMode;
use crate::movement_config::MovementConfig;
use crate::mover::Mover;
use crate::tests::fixtures::player_id;

/// Hundred ticks a second.
const STEP: Duration = Duration::from_millis(10);

/// Ragdolls of two rods with a hip between them, one over the other when standing. Either every creature has one or
/// none does.
pub(crate) struct TestBodies {
  pub(crate) ragdoll: Option<RagdollShape>,
}

impl TestBodies {
  /// Seconds a body takes to get up, by a motion named `up`, facing [`Self::UP_YAW`].
  pub(crate) const UP_TIME: f32 = 0.5;

  pub(crate) const UP_YAW: f32 = 1.0;

  pub(crate) fn new() -> Self {
    Self {
      ragdoll: Some(RagdollShape::new(&Self::create_parts()).expect("a ragdoll")),
    }
  }

  fn create_parts() -> Vec<RagdollPart> {
    let rod = |parent: Option<usize>, height: f32| RagdollPart {
      parent,
      pieces: vec![ObstaclePart::Capsule {
        center: Vec3::Y * 0.4,
        rotation: Quat::IDENTITY,
        half_height: 0.3,
        radius: 0.1,
      }],
      place: ObstaclePlace {
        position: Vec3::Y * height,
        rotation: Quat::IDENTITY,
      },
      mass: 40.0,
      ranges: [JointRange { min: -1.0, max: 1.0 }; 3],
      twist: 1,
    };

    vec![rod(None, 0.8), rod(Some(0), 0.0)]
  }
}

impl KnockdownBodies for TestBodies {
  fn find_ragdoll(&self, _: ObjectId) -> Option<&RagdollShape> {
    self.ragdoll.as_ref()
  }

  fn find_parts(&self, objects: &ObjectRegistry, id: ObjectId, _: Option<&Knockdown>) -> Vec<RigidBodyState> {
    let feet: Vec3 = objects.get_place(id).expect("a place").position;

    Self::create_parts()
      .iter()
      .map(|part| {
        RigidBodyState::from(ObstaclePlace {
          position: part.place.position + feet,
          ..part.place
        })
      })
      .collect()
  }

  fn list_get_ups(&self, _: ObjectId, parts: &[RigidBodyState]) -> Vec<GetUp> {
    vec![GetUp {
      motion: Some(Arc::from("up")),
      position: parts[0].position,
      yaw: Self::UP_YAW,
      seconds: Self::UP_TIME,
    }]
  }

  fn find_character(&self, _: &ObjectRegistry, _: ObjectId) -> Option<CharacterControllerSettings> {
    Some(CharacterControllerSettings::default())
  }

  fn list_still(&self, _: &ObjectRegistry, _: &[Vec3], _: f32) -> Vec<StillBody<'_>> {
    Vec::new()
  }
}

/// Creatures on a level with their movers and knockdown rows.
pub(crate) struct FallScene {
  pub(crate) config: MovementConfig,
  pub(crate) physics: PhysicsWorld,
  pub(crate) objects: ObjectRegistry,
  pub(crate) movers: Store<Mover, Online>,
  pub(crate) bodies: Store<CharacterBody, Online>,
  pub(crate) knockdowns: Store<Knockdown, Persistent>,
  pub(crate) ragdolls: TestBodies,
  pub(crate) events: Vec<MoverEvent>,
  pub(crate) tick: u64,
}

impl FallScene {
  pub(crate) fn new(physics: PhysicsWorld, objects: ObjectRegistry) -> Self {
    Self {
      config: MovementConfig::default(),
      physics,
      objects,
      movers: Store::default(),
      bodies: Store::default(),
      knockdowns: Store::default(),
      ragdolls: TestBodies::new(),
      events: Vec::new(),
      tick: 1,
    }
  }

  /// Adds a creature of `health` walking the mesh at `position`.
  pub(crate) fn add(&mut self, position: Vec3, health: f32) -> ObjectId {
    let id: ObjectId = self
      .objects
      .create_in_play(
        "stalker",
        &ClsId::AiStlS,
        ObjectPlace {
          position,
          ..self.objects.get_place(player_id()).expect("a place")
        },
      )
      .expect("a creature");

    self.objects.set_creature(id, ObjectCreature { health });
    self.objects.bring_online(id, 0);
    self.movers.insert(id, Mover::new(MovementMode::NavWalk), 0);

    id
  }

  /// Gives the player a body that walks by keys.
  pub(crate) fn walk_player(&mut self) -> ObjectId {
    let id: ObjectId = player_id();
    let feet: Vec3 = self.objects.get_place(id).expect("a place").position;
    let mut body: CharacterBody = CharacterBody::default();

    body.stand_at(&self.config, feet);
    self.objects.set_creature(id, ObjectCreature { health: 1.0 });
    self.objects.bring_online(id, 0);
    self.movers.insert(id, Mover::new(MovementMode::Walk), 0);
    self.bodies.insert(id, body, 0);

    id
  }

  pub(crate) fn lend(&mut self) -> KnockdownContext<'_> {
    KnockdownContext {
      time: LoopTime {
        tick: self.tick,
        step: STEP,
      },
      config: &self.config,
      knockdowns: &mut self.knockdowns,
      movers: &mut self.movers,
      bodies: &mut self.bodies,
      objects: &mut self.objects,
      physics: &mut self.physics,
      ragdolls: &self.ragdolls,
      navigation_mesh: None,
    }
  }

  /// Steps the falls `ticks` times.
  pub(crate) fn step(&mut self, ticks: u64) {
    for _ in 0..ticks {
      let mut events: Vec<MoverEvent> = std::mem::take(&mut self.events);

      Knockdowns::step(&mut self.lend(), &mut events).expect("stepped");
      self.events = events;
      self.tick += 1;
    }
  }

  /// Steps until `is_done`, at most `ticks` times, and returns the number of ticks taken.
  pub(crate) fn step_until(&mut self, ticks: u64, is_done: impl Fn(&Self) -> bool) -> u64 {
    let since: u64 = self.tick;

    while !is_done(self) {
      assert!(self.tick - since < ticks, "not done in {ticks} ticks");
      self.step(1);
    }

    self.tick - since
  }

  pub(crate) fn get_mode(&self, id: ObjectId) -> MovementMode {
    self.movers.get(id).expect("a mover").get_mode()
  }
}
