use std::f32::consts::TAU;

use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectId, ObjectPlace, ObjectRecord};
use xrf_math::glam::Vec3;

use crate::locomotion::locomotion_context::LocomotionContext;
use crate::locomotion::locomotion_settings::LocomotionSettings;
use crate::locomotion::move_target::MoveTarget;
use crate::navigation::move_status::MoveStatus;
use crate::navigation::navigation_raycast::NavigationRaycast;

/// Locomotion, a game loop system: moves each online object with a move target toward it at the target's speed in
/// the level's plane, over the navigation grid's links and on its ground, and turns it toward where it travels at its
/// section's rotation rate. Where no link leads on it stands, its move failed. On a level without a grid heights follow
/// the targets'. Places are written as moves, and only when they change. It keeps no state: navigation sets the targets
/// in the world's navigation stores, which a step reads.
#[derive(Clone, Copy, Debug)]
pub struct Locomotion;

impl Locomotion {
  /// Advances every object with a target in id order, as far as the navigation grid's links lead. One they stop, or
  /// that stands off the grid, has its move failed unless its request is reached where it stands. One whose section has
  /// no settings stands, as the patrol command refuses it.
  pub fn step(time: &LoopTime, context: LocomotionContext<'_>) {
    let LocomotionContext {
      config,
      stores,
      objects,
      navigation_grid,
    } = context;
    let step: f32 = time.step.as_secs_f32();
    let mut failed: Vec<ObjectId> = Vec::new();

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
      let mut moved: ObjectPlace = Self::advance(place, target, settings, step);

      if let Some(grid) = navigation_grid {
        let walk: Option<NavigationRaycast> = grid.raycast(place.position, place.level_vertex, moved.position);

        match walk {
          Some(walk) => {
            moved.position = walk.location.position;
            moved.level_vertex = Some(walk.location.level_vertex);
          }
          None => moved = place,
        }

        let is_stopped: bool = walk.is_none_or(|walk| walk.is_blocked);
        let is_reached: bool = stores
          .requests
          .get(id)
          .is_some_and(|request| request.is_reached_at(moved.position));

        if is_stopped && !is_reached {
          if walk.is_none() {
            log::debug!(
              "Object {id} stands off the level's AI map at {}, so its move fails",
              place.position
            );
          }

          failed.push(id);
        }
      }

      if moved != place {
        objects.move_to(id, moved);
      }
    }

    for id in failed {
      stores.statuses.insert(id, MoveStatus::Failed, time.tick);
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

  /// Returns `angle` in radians brought within half a turn of zero.
  fn wrap_angle(angle: f32) -> f32 {
    angle - TAU * (angle / TAU).round()
  }
}
