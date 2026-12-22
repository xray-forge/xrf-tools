use std::f32::consts::TAU;

use xrf_game_contract::MovementHeading;
use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectPlace, ObjectRecord};
use xrf_math::glam::Vec3;

use crate::goal::move_request::MoveRequest;
use crate::locomotion::locomotion_settings::LocomotionSettings;
use crate::path::path_agent::PathAgent;
use crate::path::path_step::PathStep;
use crate::path::path_view::PathView;
use crate::steering::steering_context::SteeringContext;
use crate::steering::steering_output::SteeringOutput;

/// Turns the move and the focus picked for a creature into what it asks its body for, moving nobody: every creature
/// steers over where all stood as the tick began. It keeps no state; a creature's way to its goal is a row of the
/// world's navigation stores.
#[derive(Clone, Copy, Debug)]
pub struct Steering;

impl Steering {
  /// Steers the context's creature at the tick of `time`: along its path to the goal asked, which the planner keeps;
  /// standing with its path kept where asked to hold; standing with none where asked nothing. It turns to its focus, or
  /// else along its way, at its section's rotation rate. `None` for a creature with no record.
  pub fn steer(
    time: &LoopTime,
    SteeringContext {
      id,
      request,
      focus,
      velocity,
      config,
      paths,
      objects,
      navigation_grid,
    }: SteeringContext<'_>,
  ) -> Option<SteeringOutput> {
    let place: ObjectPlace = objects.get_place(id)?;
    let seconds: f32 = time.step.as_secs_f32();
    // A section with no settings neither walks nor turns.
    let settings: Option<&LocomotionSettings> = objects
      .get_records()
      .get(id)
      .and_then(|record: &ObjectRecord| config.locomotion.get(&record.section));
    let velocity: Vec3 = match request {
      Some(MoveRequest::Go { goal, .. }) => {
        let step: Option<PathStep> = navigation_grid
          .zip(settings)
          .zip(paths.get(id).filter(|path| path.goal == goal))
          .map(|((grid, settings), path)| {
            let view: PathView<'_> = PathView {
              grid,
              place: &place,
              tick: time.tick,
            };

            path.step(view, PathAgent { velocity, settings }, seconds)
          });

        if let Some(PathStep { passed, status, .. }) = step
          && let Some(mut path) = paths.get_mut(id, time.tick)
          && (passed > 0 || path.status != status)
        {
          path.turns.drain(..passed);
          path.status = status;
        }

        step.map_or(Vec3::ZERO, |step| step.velocity)
      }
      Some(MoveRequest::Hold) => Vec3::ZERO,
      None => {
        paths.remove(id);

        Vec3::ZERO
      }
    };
    let rotation_rate: f32 = settings.map_or(0.0, |settings| settings.rotation_rate);
    let way: Vec3 = focus.map_or(velocity, |focus| focus - place.position);

    Some(SteeringOutput {
      velocity,
      heading: Self::turn(
        MovementHeading::of_angles(place.direction),
        way,
        rotation_rate * seconds,
      ),
    })
  }

  /// Returns `heading` turned the short way toward `way` in the level's plane by `most` radians at most; as it is for a
  /// way straight up, down or nowhere. Only basic float operations and `ObjectPlace::get_facing`, so it repeats on
  /// every platform.
  fn turn(heading: MovementHeading, way: Vec3, most: f32) -> MovementHeading {
    if way.x == 0.0 && way.z == 0.0 {
      return heading;
    }

    let facing: MovementHeading = MovementHeading::of_angles(ObjectPlace::get_facing(way));
    let turn: f32 = Self::wrap_angle(facing.yaw - heading.yaw).max(-most).min(most);

    MovementHeading {
      yaw: Self::wrap_angle(heading.yaw + turn),
      ..heading
    }
  }

  /// Returns `angle` in radians brought within half a turn of zero.
  fn wrap_angle(angle: f32) -> f32 {
    angle - TAU * (angle / TAU).round()
  }
}
