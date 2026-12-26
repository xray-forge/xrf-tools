use xrf_collections::BTreeMap;
use xrf_error::XrfResult;
use xrf_game_behaviour::{AttackBodies, AttackGait, Stagger};
use xrf_game_collision::{CreatureShapes, Obstacles};
use xrf_game_movement::{Leap, MovementMode, Mover};
use xrf_game_navigation::LocomotionSettings;
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_world::{Online, Store};
use xrf_math::glam::Vec3;
use xrf_physics::{CharacterControllerSettings, PhysicsWorld};

/// Attackers' bodies as their movers move them, and the leaps they may make through the level's physics.
pub(crate) struct GameAttackBodies<'a> {
  pub(crate) movers: &'a Store<Mover, Online>,
  pub(crate) staggers: &'a Store<Stagger, Online>,
  pub(crate) tick: u64,
  pub(crate) objects: &'a ObjectRegistry,
  pub(crate) creatures: &'a CreatureShapes,
  pub(crate) locomotion: &'a BTreeMap<String, LocomotionSettings>,
  pub(crate) obstacles: &'a Obstacles,
  pub(crate) physics: &'a PhysicsWorld,
}

impl GameAttackBodies<'_> {
  /// Whether creature `id` going at `speed` runs.
  fn is_running(&self, id: ObjectId, speed: f32) -> bool {
    self
      .objects
      .get_records()
      .get(id)
      .and_then(|record| self.locomotion.get(&record.section))
      .is_some_and(|settings| settings.is_running(speed))
  }
}

impl AttackBodies for GameAttackBodies<'_> {
  fn get_gait(&self, id: ObjectId) -> AttackGait {
    if self
      .staggers
      .get(id)
      .is_some_and(|stagger| stagger.find_motion(self.tick).is_some())
    {
      return AttackGait::Helpless;
    }

    match self.movers.get(id) {
      Some(mover) if mover.get_mode() == MovementMode::Down => AttackGait::Helpless,
      Some(mover) if mover.get_mode() == MovementMode::Falling => AttackGait::InAir,
      Some(mover) if self.is_running(id, mover.get_velocity().length()) => AttackGait::Running,
      _ => AttackGait::Standing,
    }
  }

  fn find_jump(&self, id: ObjectId, goal: Vec3, haste: f32) -> XrfResult<Option<Vec3>> {
    let (Some(mover), Some(place)) = (self.movers.get(id), self.objects.get_place(id)) else {
      return Ok(None);
    };
    let character: Option<CharacterControllerSettings> =
      self.obstacles.find_character(self.creatures, self.objects, id);
    let Some(character) = character else {
      return Ok(None);
    };

    Ok(
      Leap::find(self.physics, &character, place.position, goal, haste)?
        .map(|velocity| velocity - mover.get_velocity()),
    )
  }
}
