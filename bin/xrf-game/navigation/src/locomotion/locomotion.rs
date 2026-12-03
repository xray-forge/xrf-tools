use std::convert::Infallible;
use std::f32::consts::TAU;
use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_loop::{LoopOutcome, LoopSystem, LoopTime};
use xrf_game_objects::{ObjectId, ObjectLifecycle, ObjectPlace, ObjectRecord, ObjectTable, StateDigest, StateHasher};
use xrf_math::glam::Vec3;

use crate::locomotion::locomotion_config::LocomotionConfig;
use crate::locomotion::locomotion_context::LocomotionContext;
use crate::locomotion::locomotion_settings::LocomotionSettings;
use crate::locomotion::move_target::MoveTarget;
use crate::navigation::navigation_grid::NavigationGrid;

/// Locomotion, a game loop system: moves each online object with a move target toward it at the target's speed in
/// the level's plane, stands it on the navigation grid's ground (its height following in step off the grid), and turns
/// it toward where it travels at its section's rotation rate. Places are written as moves, and only when they change.
/// Navigation sets the targets, lent by the game state.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Locomotion {
  /// Move targets by object, set by navigation.
  targets: ObjectTable<MoveTarget>,
  config: Arc<LocomotionConfig>,
}

impl Locomotion {
  /// Creates locomotion turning creatures by their sections' settings in `config`.
  pub fn new(config: Arc<LocomotionConfig>) -> Self {
    Self {
      targets: ObjectTable::default(),
      config,
    }
  }

  pub fn get_config(&self) -> &LocomotionConfig {
    &self.config
  }

  /// Sets object `id`'s move target, replacing any it had (Detour `requestMoveTarget`).
  pub fn set_target(&mut self, id: ObjectId, target: MoveTarget) {
    self.targets.insert(id, target);
  }

  /// Drops object `id`'s move target, leaving it where it stands (Detour `resetMoveTarget`).
  pub fn clear_target(&mut self, id: ObjectId) {
    self.targets.remove(id);
  }

  /// Keeps only the targets of objects `keep` answers `true` for, in one walk.
  pub fn retain_targets(&mut self, mut keep: impl FnMut(ObjectId) -> bool) {
    self.targets.retain(|id, _| keep(id));
  }

  /// Returns object `id`'s move target; `None` without one.
  pub fn get_target(&self, id: ObjectId) -> Option<&MoveTarget> {
    self.targets.get(id)
  }

  pub fn get_targets(&self) -> &ObjectTable<MoveTarget> {
    &self.targets
  }

  /// Returns `place` moved `step` seconds toward `target`: at most its speed times `step` along the level's plane,
  /// never past it, with the height moved by the same share of the way, and facing turned toward the travel at the
  /// rotation rate of `settings`. Only basic float operations and `ObjectPlace::get_facing`, so it repeats on every
  /// platform.
  pub fn advance(place: ObjectPlace, target: &MoveTarget, settings: &LocomotionSettings, step: f32) -> ObjectPlace {
    let offset: Vec3 = target.position - place.position;
    let travel: Vec3 = Vec3::new(offset.x, 0.0, offset.z);
    let distance: f32 = travel.length();
    let reach: f32 = target.speed * step;

    if distance <= 0.0 {
      return ObjectPlace {
        position: target.position,
        level_vertex: Some(target.level_vertex),
        ..place
      };
    }

    let position: Vec3 = if reach >= distance {
      target.position
    } else {
      place.position + offset * (reach / distance)
    };
    let most: f32 = settings.rotation_rate * step;
    let turn: f32 = Self::wrap_angle(ObjectPlace::get_facing(travel).y - place.direction.y);
    let yaw: f32 = Self::wrap_angle(place.direction.y + turn.max(-most).min(most));

    ObjectPlace {
      position,
      direction: Vec3::new(place.direction.x, yaw, place.direction.z),
      level_vertex: Some(target.level_vertex),
      ..place
    }
  }

  /// Returns `moved` stood on the ground of `grid`: its height on the plane of the node under it and its level vertex
  /// that node's, found from the vertex `from` stood on and its height. Off the grid or over a cell with no node,
  /// `moved` is kept as [`Self::advance`] gave it.
  pub fn ground(moved: ObjectPlace, from: &ObjectPlace, grid: &NavigationGrid) -> ObjectPlace {
    let probe: Vec3 = Vec3::new(moved.position.x, from.position.y, moved.position.z);

    match grid.project_point(probe, from.level_vertex) {
      Some(location) => ObjectPlace {
        position: location.position,
        level_vertex: Some(location.level_vertex),
        ..moved
      },
      None => moved,
    }
  }

  /// Returns `angle` in radians brought within half a turn of zero.
  fn wrap_angle(angle: f32) -> f32 {
    angle - TAU * (angle / TAU).round()
  }
}

impl StateDigest for Locomotion {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      targets,
      // Read once from the configs at the game's start and shared, never written during a game.
      config: _,
    } = self;

    targets.digest(hasher);
  }
}

impl LoopSystem for Locomotion {
  /// No external commands: navigation writes its targets.
  type Command = Infallible;
  type Error = Infallible;
  type CommandContext<'a> = ();
  type Context<'a> = LocomotionContext<'a>;
  type Deferred = ObjectLifecycle;

  fn apply(&mut self, command: Infallible, (): ()) -> LoopOutcome<Infallible> {
    match command {}
  }

  /// Advances every object with a target in id order, standing it on the navigation grid's ground where the grid covers
  /// it. One whose section has no settings stands, as the patrol command refuses it.
  fn step(
    &mut self,
    time: &LoopTime,
    LocomotionContext {
      objects,
      navigation_grid,
    }: LocomotionContext<'_>,
  ) -> XrfResult<()> {
    let step: f32 = time.step.as_secs_f32();

    for (id, target) in self.targets.iter() {
      let Some(place) = objects.get_place(id) else {
        continue;
      };
      let Some(settings) = objects
        .get_records()
        .get(id)
        .and_then(|record: &ObjectRecord| self.config.get(&record.section))
      else {
        continue;
      };
      let advanced: ObjectPlace = Self::advance(place, target, settings, step);
      let moved: ObjectPlace = match navigation_grid {
        Some(grid) => Self::ground(advanced, &place, grid),
        None => advanced,
      };

      if moved != place {
        objects.move_to(id, moved);
      }
    }

    Ok(())
  }

  /// Drops the targets of objects released or taken offline.
  fn apply_deferred(&mut self, lifecycle: &ObjectLifecycle) {
    self.targets.forget_offline(lifecycle);
    self.targets.forget(lifecycle);
  }
}
