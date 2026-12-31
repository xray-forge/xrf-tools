use std::fmt;
use std::sync::Arc;

use oxijolt::{
  Activation, BodyId, BodySettings, CharacterId, CharacterSettings, CollideShape, CollideShapeHit,
  ExtendedUpdateSettings, GroundState as JoltGroundState, ObjectLayer, Quat, QueryFilter, RayCast, RayCastHit, Shape,
  ShapeCast, ShapeCastHit, WorldSettings,
};
use xrf_collections::BTreeMap;
use xrf_error::{XrfError, XrfResult};
use xrf_math::Aabb;
use xrf_math::glam::{self, Vec3};

use crate::character::character_controller_entry::CharacterControllerEntry;
use crate::character::character_controller_id::CharacterControllerId;
use crate::character::character_controller_settings::CharacterControllerSettings;
use crate::character::character_controller_state::CharacterControllerState;
use crate::character::ground_state::GroundState;
use crate::jolt::jolt_vectors::JoltVectors;
use crate::level::level_ray_hit::LevelRayHit;
use crate::level::physics_level::PhysicsLevel;
use crate::level::solid_sweep_hit::SolidSweepHit;
use crate::obstacle::obstacle_id::ObstacleId;
use crate::obstacle::obstacle_motion::ObstacleMotion;
use crate::obstacle::obstacle_place::ObstaclePlace;
use crate::obstacle::obstacle_shape::ObstacleShape;

/// Physics world of a level's collision and its characters, stepped at the game loop's fixed rate.
pub struct PhysicsWorld {
  world: oxijolt::PhysicsWorld,
  /// Body of the level's solid faces.
  solid: Option<BodyId>,
  /// Shape of the solid faces, also placed in the worlds that ragdolls fall in.
  pub(crate) solid_shape: Option<Arc<Shape>>,
  /// Body of the level's passable faces, seen only by rays and the passable-material query.
  passable: Option<BodyId>,
  /// Body of the level's injurious passable faces, seen only by rays.
  injurious: Option<BodyId>,
  /// Character entries by raw character id.
  characters: BTreeMap<u32, CharacterControllerEntry>,
  /// Box around the level's collision; `None` without a level.
  level_bounds: Option<Aabb>,
}

impl PhysicsWorld {
  /// X-Ray's gravity along `-y`, in m/s², twice Earth's (`default_world_gravity` in `Physics.cpp`).
  pub const GRAVITY: Vec3 = Vec3::new(0.0, -2.0 * 9.81, 0.0);

  /// Minimum capsule cylinder length in metres, so a short character stays a capsule.
  const LEAST_CYLINDER: f32 = 0.01;

  /// Penetration allowed when reshaping a character, in metres.
  const RESHAPE_PENETRATION: f32 = 0.02;

  /// Largest absolute value of each coordinate of a character or body, in metres.
  pub const MAX_POSITION: f32 = oxijolt::limits::MAX_POSITION;

  /// Layers of the level's faces; a query limited to them skips creatures.
  const LEVEL_LAYERS: &'static [ObjectLayer] = &[ObjectLayer::NON_MOVING];

  /// Creates an empty world.
  ///
  /// # Errors
  ///
  /// Returns an error when the engine cannot start.
  pub fn new() -> XrfResult<Self> {
    // Nothing in this world falls or is pushed, so a step only sorts the moved bodies and needs no threads of its own.
    let settings: WorldSettings = WorldSettings::default()
      .gravity(JoltVectors::create_vector(Self::GRAVITY))
      .single_threaded();

    Ok(Self {
      world: oxijolt::PhysicsWorld::new(settings).map_err(Self::create_error)?,
      solid: None,
      solid_shape: None,
      passable: None,
      injurious: None,
      characters: BTreeMap::new(),
      level_bounds: None,
    })
  }

  /// Returns whether a character or body may stand at `position`: finite, with each coordinate at most
  /// [`Self::MAX_POSITION`] from the origin.
  pub fn is_in_frame(position: Vec3) -> bool {
    position.is_finite() && position.abs().max_element() <= Self::MAX_POSITION
  }

  /// Returns the box around the level's collision, beyond whose sides and bottom a bullet stops; `None` without a
  /// level.
  pub fn get_level_bounds(&self) -> Option<Aabb> {
    self.level_bounds
  }

  /// Creates a world with the solid, passable and injurious faces of `level`.
  ///
  /// # Errors
  ///
  /// Returns an error when the engine cannot start or refuses the level.
  pub fn with_level(level: &PhysicsLevel) -> XrfResult<Self> {
    let mut world: Self = Self::new()?;
    let mut create = |shape: Option<&Shape>| {
      shape
        .map(|shape| world.world.create_body(shape, &BodySettings::new_static()))
        .transpose()
        .map_err(Self::create_error)
    };
    let solid: Option<BodyId> = create(Some(&level.shape))?;
    let passable: Option<BodyId> = create(level.passable_shape.as_ref())?;
    let injurious: Option<BodyId> = create(level.injurious_shape.as_ref())?;

    world.solid = solid;
    world.solid_shape = Some(Arc::clone(&level.shape));
    world.passable = passable;
    world.injurious = injurious;
    world.level_bounds = Some(level.bounds);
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

  /// Creates a character shaped by `settings` with its feet at `feet`. Its contacts are collected there, as after every
  /// move, so it reports its ground at once.
  ///
  /// # Errors
  ///
  /// Returns an error when the settings or the position are out of the engine's range.
  pub fn create_character(
    &mut self,
    settings: &CharacterControllerSettings,
    feet: Vec3,
  ) -> XrfResult<CharacterControllerId> {
    let character: CharacterSettings<'_> = CharacterSettings::humanoid(settings.height, settings.radius)
      .map_err(Self::create_error)?
      .mass(settings.mass)
      .max_slope_angle(settings.max_slope_degrees.to_radians());
    let id: CharacterId = self
      .world
      .create_character(&character, JoltVectors::create_position(feet), Quat::IDENTITY)
      .map_err(Self::create_error)?;
    self.characters.insert(
      id.to_raw(),
      CharacterControllerEntry {
        update: ExtendedUpdateSettings::default().walk_stairs_step_up(oxijolt::Vec3::new(0.0, settings.step_up, 0.0)),
        radius: settings.radius,
        height: settings.height,
        own_obstacle: settings.own_obstacle,
      },
    );
    self.refresh_contacts(CharacterControllerId(id))?;

    Ok(CharacterControllerId(id))
  }

  /// Sets the height of `controller` to `height` metres with its feet in place, for crouching and standing up, and
  /// returns whether the new capsule fits. A capsule that does not fit leaves the character unchanged. The capsule
  /// narrows when `height` is under twice its radius.
  ///
  /// # Errors
  ///
  /// Returns an error when the world holds no such character or the height is out of the engine's range.
  pub fn reshape_character(&mut self, controller: CharacterControllerId, height: f32) -> XrfResult<bool> {
    let entry: CharacterControllerEntry = self.get_entry(controller)?;
    let capsule: Shape = Self::create_capsule(entry.radius, height)?;
    let is_solid = self.create_solid_predicate(entry.own_obstacle);
    let filter: QueryFilter<'_> = QueryFilter::new().body_filter(&is_solid);
    let offset: oxijolt::Vec3 = self
      .world
      .character(controller.0)
      .map_err(Self::create_error)?
      .shape_offset();
    let mut character = self.world.character_mut(controller.0).map_err(Self::create_error)?;

    // The fit is tested at the capsule's offset, so the offset is set first, and restored when the capsule does not
    // fit.
    character
      .set_shape_offset(oxijolt::Vec3::new(0.0, height / 2.0, 0.0))
      .map_err(Self::create_error)?;

    let is_fitted: bool = character
      .set_shape(&capsule, Self::RESHAPE_PENETRATION, &filter)
      .map_err(Self::create_error)?;

    if is_fitted {
      if let Some(entry) = self.characters.get_mut(&controller.0.to_raw()) {
        entry.height = height;
      }
    } else {
      character.set_shape_offset(offset).map_err(Self::create_error)?;
    }

    Ok(is_fitted)
  }

  /// Removes `controller`.
  ///
  /// # Errors
  ///
  /// Returns an error when the world holds no such character.
  pub fn remove_character(&mut self, controller: CharacterControllerId) -> XrfResult {
    self.characters.remove(&controller.0.to_raw());
    self.world.remove_character(controller.0).map_err(Self::create_error)
  }

  /// Returns the state of `controller`.
  ///
  /// # Errors
  ///
  /// Returns an error when the world holds no such character.
  pub fn get_character(&self, controller: CharacterControllerId) -> XrfResult<CharacterControllerState> {
    let character = self.world.character(controller.0).map_err(Self::create_error)?;
    let ground: GroundState = match character.ground_state() {
      JoltGroundState::OnGround => GroundState::OnGround,
      JoltGroundState::OnSteepGround => GroundState::OnSteepGround,
      JoltGroundState::NotSupported | JoltGroundState::InAir => GroundState::InAir,
    };
    // Each child of the level's compound holds its material id as user data.
    let ground_material: Option<u16> = (ground != GroundState::InAir)
      .then(|| character.ground_compound_child())
      .flatten()
      .and_then(|child| u16::try_from(child.user_data).ok());
    let feet: Vec3 = JoltVectors::read_position(character.position());

    Ok(CharacterControllerState {
      feet,
      ground,
      ground_material,
      passable_material: self.find_passable_material(self.get_entry(controller)?, feet)?,
    })
  }

  /// Moves `controller` at `velocity` (m/s, without gravity) for `step` seconds and returns its new state. The
  /// character slides along walls, climbs steps and sticks to the floor going down.
  ///
  /// Jolt's update leaves the contacts of its last slide, which the next update reads, so the contacts are collected
  /// anew where the character stopped. A character created later on the same feet then moves on bit for bit as this
  /// one.
  ///
  /// # Errors
  ///
  /// Returns an error when the world holds no such character or the move is out of the engine's range.
  pub fn move_character(
    &mut self,
    controller: CharacterControllerId,
    velocity: Vec3,
    step: f32,
  ) -> XrfResult<CharacterControllerState> {
    let CharacterControllerEntry {
      update, own_obstacle, ..
    } = self.get_entry(controller)?;
    let is_solid = self.create_solid_predicate(own_obstacle);

    self
      .world
      .character_mut(controller.0)
      .map_err(Self::create_error)?
      .set_linear_velocity(JoltVectors::create_vector(velocity))
      .map_err(Self::create_error)?;
    self
      .world
      .update_character(
        controller.0,
        step,
        JoltVectors::create_vector(Self::GRAVITY),
        &update,
        &QueryFilter::new().body_filter(&is_solid),
      )
      .map_err(Self::create_error)?;
    self.refresh_contacts(controller)?;

    self.get_character(controller)
  }

  /// Creates an obstacle of `shape` at `place`. Characters collide with it, stand on it and climb it as they do the
  /// level's faces; level rays pass it.
  ///
  /// # Errors
  ///
  /// Returns an error when the place is out of the engine's range or the engine refuses the body.
  pub fn create_obstacle(
    &mut self,
    shape: &ObstacleShape,
    motion: ObstacleMotion,
    place: ObstaclePlace,
  ) -> XrfResult<ObstacleId> {
    let settings: BodySettings = match motion {
      ObstacleMotion::Static => BodySettings::new_static(),
      ObstacleMotion::Kinematic => BodySettings::new_kinematic(),
    }
    .position(JoltVectors::create_position(place.position))
    .rotation(JoltVectors::create_rotation(place.rotation))
    // Nothing here is pushed, and an awake body would look for bodies to push on every step it moved in.
    .activation(Activation::DontActivate);

    self
      .world
      .create_body(shape.get_shape(), &settings)
      .map(ObstacleId)
      .map_err(Self::create_error)
  }

  /// Moves `obstacle` to `place` at once.
  ///
  /// # Errors
  ///
  /// Returns an error when the world holds no such obstacle or the place is out of the engine's range.
  pub fn place_obstacle(&mut self, obstacle: ObstacleId, place: ObstaclePlace) -> XrfResult {
    self
      .world
      .body_mut(obstacle.0)
      .map_err(Self::create_error)?
      .set_position_and_rotation(
        JoltVectors::create_position(place.position),
        JoltVectors::create_rotation(place.rotation),
        Activation::DontActivate,
      )
      .map_err(Self::create_error)
  }

  /// Removes `obstacle`.
  ///
  /// # Errors
  ///
  /// Returns an error when the world holds no such obstacle.
  pub fn remove_obstacle(&mut self, obstacle: ObstacleId) -> XrfResult {
    self.world.remove_body(obstacle.0).map_err(Self::create_error)
  }

  /// Returns the height of the first solid level face or obstacle within `depth` metres straight below `point`; `None`
  /// without one.
  ///
  /// # Errors
  ///
  /// Returns an error when the ray is out of the engine's range.
  pub fn find_ground(&self, point: Vec3, depth: f32) -> XrfResult<Option<f32>> {
    let ray: RayCast = RayCast::new(
      JoltVectors::create_position(point),
      oxijolt::Vec3::new(0.0, -depth, 0.0),
    );
    let is_solid = self.create_solid_predicate(None);

    Ok(
      self
        .world
        .cast_ray(&ray, &QueryFilter::new().body_filter(&is_solid))
        .map_err(Self::create_error)?
        .map(|hit| point.y - hit.distance),
    )
  }

  /// Returns every level face crossed by the ray from `origin` along `direction`, within the direction's length. Hits
  /// come nearest first, with ties ordered by the engine's body and face ids, so the order never depends on the
  /// engine's history.
  ///
  /// Passable faces are included, bushes and injurious fields alike, each with its material, as X-Ray's bullets meet
  /// every face of the level's collision (`CBulletManager::firetrace_callback`). Characters are never hit.
  ///
  /// # Errors
  ///
  /// Returns an error when the ray is out of the engine's range or `direction` is zero.
  pub fn cast_level_ray(&self, origin: Vec3, direction: Vec3) -> XrfResult<Vec<LevelRayHit>> {
    let ray: RayCast = RayCast::new(
      JoltVectors::create_position(origin),
      JoltVectors::create_vector(direction),
    );
    let level: [Option<BodyId>; 3] = [self.solid, self.passable, self.injurious];
    let is_level = move |body: BodyId| level.contains(&Some(body));
    let hits: Vec<RayCastHit> = self
      .world
      .cast_ray_all(
        &ray,
        &QueryFilter::new()
          .object_layers(Self::LEVEL_LAYERS)
          .body_filter(&is_level),
      )
      .map_err(Self::create_error)?;

    // Each child of the level's compounds holds its material id as user data.
    Ok(
      hits
        .iter()
        .filter_map(|hit| {
          Some(LevelRayHit {
            distance: hit.distance,
            point: JoltVectors::read_position(ray.point_at(hit.fraction)),
            normal: JoltVectors::read_vector(hit.normal),
            material: u16::try_from(hit.compound_child?.user_data).ok()?,
          })
        })
        .collect(),
    )
  }

  /// Returns the distance to the first solid level face along the ray from `origin` along `direction`, within the
  /// direction's length; `None` without one. Passable and injurious faces, obstacles and characters are ignored, as
  /// X-Ray's pickup trace passes passable materials (`CActor::info_trace_callback`).
  ///
  /// # Errors
  ///
  /// Returns an error when the ray is out of the engine's range or `direction` is zero.
  pub fn cast_solid_ray(&self, origin: Vec3, direction: Vec3) -> XrfResult<Option<f32>> {
    let ray: RayCast = RayCast::new(
      JoltVectors::create_position(origin),
      JoltVectors::create_vector(direction),
    );
    let solid: Option<BodyId> = self.solid;
    let is_solid = move |body: BodyId| solid == Some(body);

    Ok(
      self
        .world
        .cast_ray(
          &ray,
          &QueryFilter::new()
            .object_layers(Self::LEVEL_LAYERS)
            .body_filter(&is_solid),
        )
        .map_err(Self::create_error)?
        .map(|hit| hit.distance),
    )
  }

  /// Returns the first solid level face or static obstacle that a sphere of `radius` metres meets on its way from
  /// `center` along `motion`, within the motion's length; `None` without one.
  ///
  /// A surface the sphere moves away from or along does not count, even one it already touches or overlaps. Passable
  /// and injurious faces, creatures' bodies and characters are ignored.
  ///
  /// # Errors
  ///
  /// Returns an error when the sweep is out of the engine's range, `motion` is zero or `radius` is not positive.
  pub fn sweep_solid_sphere(&self, center: Vec3, radius: f32, motion: Vec3) -> XrfResult<Option<SolidSweepHit>> {
    let sphere: Shape = Shape::new_sphere(radius).map_err(Self::create_error)?;
    let is_solid = self.create_solid_predicate(None);
    let hits: Vec<ShapeCastHit> = self
      .world
      .cast_shape_all(
        &ShapeCast::new(
          &sphere,
          JoltVectors::create_position(center),
          Quat::IDENTITY,
          JoltVectors::create_vector(motion),
        )
        // Without it, the normal of a surface already overlapped is not a separating one.
        .return_deepest_point(true),
        &QueryFilter::new()
          .object_layers(Self::LEVEL_LAYERS)
          .body_filter(&is_solid),
      )
      .map_err(Self::create_error)?;

    Ok(
      hits
        .iter()
        .map(|hit| SolidSweepHit {
          fraction: hit.fraction,
          normal: JoltVectors::read_vector(hit.normal),
        })
        .filter(|hit| hit.normal.dot(motion) < 0.0)
        // Of surfaces met at once, the order of the bodies in the world must not choose.
        .min_by(|hit, other| {
          let compare = |of: fn(&SolidSweepHit) -> f32| of(hit).total_cmp(&of(other));

          compare(|hit| hit.fraction)
            .then(hit.normal.dot(motion).total_cmp(&other.normal.dot(motion)))
            .then(compare(|hit| hit.normal.x))
            .then(compare(|hit| hit.normal.y))
            .then(compare(|hit| hit.normal.z))
        }),
    )
  }

  /// Returns whether the box of `half_extents` metres about `center`, turned by `rotation`, touches a solid level face
  /// from either side. Passable and injurious faces, obstacles and characters are ignored, as in
  /// [`Self::cast_solid_ray`].
  ///
  /// # Errors
  ///
  /// Returns an error when the box is out of the engine's range or an extent is not positive.
  pub fn is_box_in_solid(&self, center: Vec3, rotation: glam::Quat, half_extents: Vec3) -> XrfResult<bool> {
    let Some(solid) = self.solid else {
      return Ok(false);
    };
    // Without rounding, the box also touches faces at its corners.
    let shape: Shape =
      Shape::new_box_with_convex_radius(JoltVectors::create_vector(half_extents), 0.0).map_err(Self::create_error)?;
    let is_solid = move |body: BodyId| body == solid;
    let hits: Vec<CollideShapeHit> = self
      .world
      .collide_shape(
        &CollideShape::new(
          &shape,
          JoltVectors::create_position(center),
          JoltVectors::create_rotation(rotation.normalize()),
        )
        // A face still touches the box when the box's centre is behind it.
        .collide_with_back_faces(true),
        &QueryFilter::new()
          .object_layers(Self::LEVEL_LAYERS)
          .body_filter(&is_solid),
      )
      .map_err(Self::create_error)?;

    Ok(!hits.is_empty())
  }

  /// Returns whether a character of the settings `character` with its feet at `feet` would overlap nothing it collides
  /// with, from either side of a face. A surface it only touches does not count.
  ///
  /// # Errors
  ///
  /// Returns an error when the character's shape is refused or the feet are out of the engine's range.
  pub fn has_room(&self, character: &CharacterControllerSettings, feet: Vec3) -> XrfResult<bool> {
    let capsule: Shape = Self::create_capsule(character.radius, character.height)?;
    let is_solid = self.create_solid_predicate(character.own_obstacle);
    let hits: Vec<CollideShapeHit> = self
      .world
      .collide_shape(
        &CollideShape::new(
          &capsule,
          JoltVectors::create_position(feet + Vec3::Y * (character.height / 2.0)),
          Quat::IDENTITY,
        )
        .collide_with_back_faces(true),
        &QueryFilter::new().body_filter(&is_solid),
      )
      .map_err(Self::create_error)?;

    Ok(hits.is_empty())
  }

  /// Returns the passable material a character of `entry`'s shape with its feet at `feet` is deepest in; `None` outside
  /// any. Of equal depths the lowest id wins, so the result does not depend on the engine's hit order.
  fn find_passable_material(&self, entry: CharacterControllerEntry, feet: Vec3) -> XrfResult<Option<u16>> {
    let Some(passable) = self.passable else {
      return Ok(None);
    };
    let capsule: Shape = Self::create_capsule(entry.radius, entry.height)?;
    let keep = move |body: BodyId| body == passable;
    let hits: Vec<CollideShapeHit> = self
      .world
      .collide_shape(
        &CollideShape::new(
          &capsule,
          JoltVectors::create_position(feet + Vec3::new(0.0, entry.height / 2.0, 0.0)),
          Quat::IDENTITY,
        )
        .collide_with_back_faces(true),
        &QueryFilter::new().object_layers(Self::LEVEL_LAYERS).body_filter(&keep),
      )
      .map_err(Self::create_error)?;

    Ok(
      hits
        .iter()
        .filter_map(|hit| {
          let material: u16 = u16::try_from(hit.compound_child?.user_data).ok()?;

          Some((hit.penetration_depth, material))
        })
        .max_by(|(depth, material), (other_depth, other_material)| {
          depth.total_cmp(other_depth).then(other_material.cmp(material))
        })
        .map(|(_, material)| material),
    )
  }

  /// Collects the contacts and ground of `controller` where it stands, against the same solid bodies as its moves.
  fn refresh_contacts(&mut self, controller: CharacterControllerId) -> XrfResult {
    let is_solid = self.create_solid_predicate(self.get_entry(controller)?.own_obstacle);

    self
      .world
      .refresh_character_contacts(controller.0, &QueryFilter::new().body_filter(&is_solid))
      .map_err(Self::create_error)
  }

  /// Returns a predicate that keeps the bodies a character collides with: every one but the level's passable and
  /// injurious faces and `own_obstacle`, the character's own body.
  fn create_solid_predicate(&self, own_obstacle: Option<ObstacleId>) -> impl Fn(BodyId) -> bool + Sync + use<> {
    let passed: [Option<BodyId>; 3] = [self.passable, self.injurious, own_obstacle.map(|obstacle| obstacle.0)];

    move |body: BodyId| !passed.contains(&Some(body))
  }

  /// Creates a capsule `height` metres tall, narrower than `radius` when the height is under twice it.
  fn create_capsule(radius: f32, height: f32) -> XrfResult<Shape> {
    let radius: f32 = radius.min(height / 2.0 - Self::LEAST_CYLINDER);

    Shape::new_capsule(height / 2.0 - radius, radius).map_err(Self::create_error)
  }

  fn get_entry(&self, controller: CharacterControllerId) -> XrfResult<CharacterControllerEntry> {
    self
      .characters
      .get(&controller.0.to_raw())
      .copied()
      .ok_or_else(|| XrfError::not_found("the world holds no such character"))
  }

  pub(crate) fn create_error(error: impl fmt::Display) -> XrfError {
    XrfError::internal(format!("physics: {error}"))
  }
}

impl fmt::Debug for PhysicsWorld {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("PhysicsWorld")
      .field("characters", &self.characters.len())
      .finish_non_exhaustive()
  }
}
