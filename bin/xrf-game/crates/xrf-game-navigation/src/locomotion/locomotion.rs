use std::f32::consts::TAU;

use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectPlace, ObjectRecord};
use xrf_math::glam::Vec3;

use crate::locomotion::locomotion_context::LocomotionContext;
use crate::locomotion::locomotion_settings::LocomotionSettings;
use crate::locomotion::move_target::MoveTarget;
use crate::navigation::navigation_grid::NavigationGrid;

/// Locomotion, a game loop system: moves each online object with a move target toward it at the target's speed in
/// the level's plane, stands it on the navigation grid's ground (its height following in step off the grid), and turns
/// it toward where it travels at its section's rotation rate. Places are written as moves, and only when they change.
/// It keeps no state: navigation sets the targets in the world's navigation stores, which a step reads.
#[derive(Clone, Copy, Debug)]
pub struct Locomotion;

impl Locomotion {
  /// Advances every object with a target in id order, standing it on the navigation grid's ground where the grid covers
  /// it. One whose section has no settings stands, as the patrol command refuses it.
  pub fn step(time: &LoopTime, context: LocomotionContext<'_>) {
    let LocomotionContext {
      config,
      stores,
      objects,
      navigation_grid,
    } = context;
    let step: f32 = time.step.as_secs_f32();

    for (id, target) in stores.targets.iter() {
      let Some(place) = objects.get_place(id) else {
        continue;
      };
      let Some(settings) = objects
        .get_records()
        .get(id)
        .and_then(|record: &ObjectRecord| config.locomotion.get(&record.section))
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
