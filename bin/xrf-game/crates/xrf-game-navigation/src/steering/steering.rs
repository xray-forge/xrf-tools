use std::f32::consts::TAU;

use xrf_game_contract::MovementHeading;
use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectPlace, ObjectRecord};
use xrf_math::glam::Vec3;

use crate::navigation::move_request::MoveRequest;
use crate::navigation::path_follower::PathFollower;
use crate::steering::steering_context::SteeringContext;
use crate::steering::steering_output::SteeringOutput;

/// Turns the move and the focus picked for a creature into what it asks its body for, moving nobody: every creature
/// steers over where all stood as the tick began. It keeps no state; a creature's way to its goal is a row of the
/// world's navigation stores.
#[derive(Clone, Copy, Debug)]
pub struct Steering;

impl Steering {
  /// Steers the context's creature at the tick of `time`: along its path to the goal asked, begun anew where the goal
  /// is another; standing with its path kept where asked to hold; standing with none where asked nothing. It turns to
  /// its focus, or else along its way, at its section's rotation rate. `None` for a creature with no record.
  pub fn steer(
    time: &LoopTime,
    SteeringContext {
      id,
      request,
      focus,
      config,
      paths,
      objects,
      navigation_grid,
    }: SteeringContext<'_>,
  ) -> Option<SteeringOutput> {
    let place: ObjectPlace = objects.get_place(id)?;
    let seconds: f32 = time.step.as_secs_f32();
    let velocity: Vec3 = match request {
      Some(MoveRequest::Go(goal)) => {
        let held: Option<PathFollower> = paths.get(id).copied();
        let mut path: PathFollower = held
          .filter(|path| path.goal == goal)
          .unwrap_or_else(|| PathFollower::new(goal));
        let velocity: Vec3 = path.step(&place, navigation_grid, seconds);

        if held != Some(path) {
          paths.insert(id, path, time.tick);
        }

        velocity
      }
      Some(MoveRequest::Hold) => Vec3::ZERO,
      None => {
        paths.remove(id);

        Vec3::ZERO
      }
    };
    // A section with no settings does not turn, as it does not walk.
    let rotation_rate: f32 = objects
      .get_records()
      .get(id)
      .and_then(|record: &ObjectRecord| config.locomotion.get(&record.section))
      .map_or(0.0, |settings| settings.rotation_rate);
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
