use std::collections::BTreeMap;
use std::fmt;

use oxijolt::{
  BodySettings, CharacterId, CharacterSettings, ExtendedUpdateSettings, GroundState, Quat, QueryFilter, RayCast, Shape,
  WorldSettings,
};
use xrf_error::{XrfError, XrfResult};
use xrf_math::glam::Vec3;

use crate::actor::physics_actor_entry::PhysicsActorEntry;
use crate::actor::physics_actor_id::PhysicsActorId;
use crate::actor::physics_actor_settings::PhysicsActorSettings;
use crate::actor::physics_actor_state::PhysicsActorState;
use crate::actor::physics_ground::PhysicsGround;
use crate::jolt::jolt_vectors::JoltVectors;
use crate::level::physics_level::PhysicsLevel;

/// Physics world with a level's collision and its actors, stepped at the game loop's fixed rate.
pub struct PhysicsWorld {
  world: oxijolt::PhysicsWorld,
  /// Actor entries by raw actor id.
  actors: BTreeMap<u32, PhysicsActorEntry>,
}

impl PhysicsWorld {
  /// X-Ray's gravity along `-y`, in m/s², twice Earth's (`default_world_gravity` in `Physics.cpp`).
  pub const GRAVITY: Vec3 = Vec3::new(0.0, -2.0 * 9.81, 0.0);

  /// Minimum capsule cylinder length in metres, so a short actor stays a capsule.
  const LEAST_CYLINDER: f32 = 0.01;

  /// Penetration allowed when reshaping an actor, in metres.
  const RESHAPE_PENETRATION: f32 = 0.02;

  /// Creates an empty world.
  ///
  /// # Errors
  ///
  /// Returns an error when the engine cannot start.
  pub fn new() -> XrfResult<Self> {
    let settings: WorldSettings = WorldSettings::default().gravity(JoltVectors::create_vector(Self::GRAVITY));

    Ok(Self {
      world: oxijolt::PhysicsWorld::new(settings).map_err(Self::create_error)?,
      actors: BTreeMap::new(),
    })
  }

  /// Creates a world holding `level`'s collision.
  ///
  /// # Errors
  ///
  /// Returns an error when the engine cannot start or refuses the level.
  pub fn with_level(level: &PhysicsLevel) -> XrfResult<Self> {
    let mut world: Self = Self::new()?;

    world
      .world
      .create_body(&level.shape, &BodySettings::new_static())
      .map_err(Self::create_error)?;
    world.world.optimize_broad_phase();

    Ok(world)
  }

  /// Advances the world by `step` seconds.
  ///
  /// # Errors
  ///
  /// Returns an error when the engine rejects the step.
  pub fn step(&mut self, step: f32) -> XrfResult {
    let report = self.world.step(step).map_err(Self::create_error)?;

    if !report.is_complete() {
      log::warn!("Physics step dropped contacts its buffers had no room for: {report:?}");
    }

    Ok(())
  }

  /// Creates an actor shaped by `settings` with its feet at `feet`, grounded where it is placed.
  ///
  /// # Errors
  ///
  /// Returns an error when the settings or the position are out of the engine's range.
  pub fn create_actor(&mut self, settings: &PhysicsActorSettings, feet: Vec3) -> XrfResult<PhysicsActorId> {
    let character: CharacterSettings<'_> = CharacterSettings::humanoid(settings.height, settings.radius)
      .map_err(Self::create_error)?
      .mass(settings.mass)
      .max_slope_angle(settings.max_slope_degrees.to_radians());
    let id: CharacterId = self
      .world
      .create_character(&character, JoltVectors::create_position(feet), Quat::IDENTITY)
      .map_err(Self::create_error)?;

    self
      .world
      .refresh_character_contacts(id, &QueryFilter::new())
      .map_err(Self::create_error)?;
    self.actors.insert(
      id.to_raw(),
      PhysicsActorEntry {
        update: ExtendedUpdateSettings::default().walk_stairs_step_up(oxijolt::Vec3::new(0.0, settings.step_up, 0.0)),
        radius: settings.radius,
      },
    );

    Ok(PhysicsActorId(id))
  }

  /// Sets `actor`'s height to `height` metres on the same feet, as crouching does, and returns whether it fit. The
  /// capsule narrows when `height` is under twice its radius.
  ///
  /// # Errors
  ///
  /// Returns an error when the world holds no such actor or the height is out of the engine's range.
  pub fn reshape_actor(&mut self, actor: PhysicsActorId, height: f32) -> XrfResult<bool> {
    let entry: PhysicsActorEntry = self.get_entry(actor)?;
    let radius: f32 = entry.radius.min(height / 2.0 - Self::LEAST_CYLINDER);
    let capsule: Shape = Shape::new_capsule(height / 2.0 - radius, radius).map_err(Self::create_error)?;
    let offset: oxijolt::Vec3 = self
      .world
      .character(actor.0)
      .map_err(Self::create_error)?
      .shape_offset();
    let mut character = self.world.character_mut(actor.0).map_err(Self::create_error)?;

    // The new capsule is tested where it will stand, its bottom on the feet, so the offset moves first and moves back
    // where it does not fit.
    character
      .set_shape_offset(oxijolt::Vec3::new(0.0, height / 2.0, 0.0))
      .map_err(Self::create_error)?;

    let is_fitted: bool = character
      .set_shape(&capsule, Self::RESHAPE_PENETRATION, &QueryFilter::new())
      .map_err(Self::create_error)?;

    if !is_fitted {
      character.set_shape_offset(offset).map_err(Self::create_error)?;
    }

    Ok(is_fitted)
  }

  /// Removes `actor`.
  ///
  /// # Errors
  ///
  /// Returns an error when the world holds no such actor.
  pub fn remove_actor(&mut self, actor: PhysicsActorId) -> XrfResult {
    self.actors.remove(&actor.0.to_raw());
    self.world.remove_character(actor.0).map_err(Self::create_error)
  }

  /// Returns where `actor` stands.
  ///
  /// # Errors
  ///
  /// Returns an error when the world holds no such actor.
  pub fn get_actor(&self, actor: PhysicsActorId) -> XrfResult<PhysicsActorState> {
    let character = self.world.character(actor.0).map_err(Self::create_error)?;
    let ground: PhysicsGround = match character.ground_state() {
      GroundState::OnGround => PhysicsGround::Standing,
      GroundState::OnSteepGround => PhysicsGround::Steep,
      GroundState::NotSupported | GroundState::InAir => PhysicsGround::Air,
    };
    // The level's compound names each child's material in its user data.
    let ground_material: Option<u16> = (ground != PhysicsGround::Air)
      .then(|| character.ground_compound_child())
      .flatten()
      .and_then(|child| u16::try_from(child.user_data).ok());

    Ok(PhysicsActorState {
      feet: JoltVectors::read_position(character.position()),
      ground,
      ground_material,
    })
  }

  /// Moves `actor` at `velocity` (m/s, without gravity) for `step` seconds and returns where it stands. The actor
  /// slides along walls, climbs steps, and sticks to the floor going down.
  ///
  /// # Errors
  ///
  /// Returns an error when the world holds no such actor or the move is out of the engine's range.
  pub fn move_actor(&mut self, actor: PhysicsActorId, velocity: Vec3, step: f32) -> XrfResult<PhysicsActorState> {
    let update: ExtendedUpdateSettings = self.get_entry(actor)?.update;

    self
      .world
      .character_mut(actor.0)
      .map_err(Self::create_error)?
      .set_linear_velocity(JoltVectors::create_vector(velocity))
      .map_err(Self::create_error)?;
    self
      .world
      .update_character(
        actor.0,
        step,
        JoltVectors::create_vector(Self::GRAVITY),
        &update,
        &QueryFilter::new(),
      )
      .map_err(Self::create_error)?;

    self.get_actor(actor)
  }

  /// Returns the height of the first surface within `depth` metres straight below `point`, if any.
  ///
  /// # Errors
  ///
  /// Returns an error when the ray is out of the engine's range.
  pub fn find_ground(&self, point: Vec3, depth: f32) -> XrfResult<Option<f32>> {
    let ray: RayCast = RayCast::new(
      JoltVectors::create_position(point),
      oxijolt::Vec3::new(0.0, -depth, 0.0),
    );

    Ok(
      self
        .world
        .cast_ray(&ray, &QueryFilter::new())
        .map_err(Self::create_error)?
        .map(|hit| point.y - hit.distance),
    )
  }

  fn get_entry(&self, actor: PhysicsActorId) -> XrfResult<PhysicsActorEntry> {
    self
      .actors
      .get(&actor.0.to_raw())
      .copied()
      .ok_or_else(|| XrfError::new_not_found_error("the world holds no such actor"))
  }

  fn create_error(error: impl fmt::Display) -> XrfError {
    XrfError::new_unexpected_error(format!("physics: {error}"))
  }
}

impl fmt::Debug for PhysicsWorld {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("PhysicsWorld")
      .field("actors", &self.actors.len())
      .finish_non_exhaustive()
  }
}
