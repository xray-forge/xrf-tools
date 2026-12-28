use std::f32::consts::TAU;

use xrf_game_contract::MovementHeading;
use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectPlace, ObjectRecord};
use xrf_math::glam::Vec3;

use crate::avoidance::avoidance_context::AvoidanceContext;
use crate::avoidance::body_contact::BodyContact;
use crate::avoidance::velocity_sampler::VelocitySampler;
use crate::crowd::crowd::Crowd;
use crate::crowd::crowd_body::CrowdBody;
use crate::goal::move_request::MoveRequest;
use crate::locomotion::locomotion_settings::LocomotionSettings;
use crate::path::path_agent::PathAgent;
use crate::path::path_follower::PathFollower;
use crate::path::path_progress::PathProgress;
use crate::path::path_step::PathStep;
use crate::path::path_view::PathView;
use crate::steering::steering_context::SteeringContext;
use crate::steering::steering_output::SteeringOutput;

/// Turns the move and the focus picked for a creature into a velocity and a heading, moving nobody.
///
/// Every creature steers by the places at the start of the tick, so their order changes nothing. It keeps no state.
#[derive(Clone, Copy, Debug)]
pub struct Steering;

impl Steering {
  /// Metres within which a creature avoids others.
  const NEIGHBOUR_DISTANCE: f32 = 6.0;

  /// Most neighbours considered, the nearest first: more than fit around the largest body.
  const MOST_NEIGHBOURS: usize = 12;

  /// Steers the context's creature for the tick of `time`, or returns `None` for one without a record.
  ///
  /// It goes along its planned path to the requested goal, round others and never into them, and steps off a ledge once
  /// there is room below. On hold it stands and keeps its path, and without a request it stands and loses it. It turns
  /// to its focus, or else along its way, at its section's rotation rate.
  pub fn steer(time: &LoopTime, mut context: SteeringContext<'_>) -> Option<SteeringOutput> {
    let place: ObjectPlace = context.objects.get_place(context.id)?;
    let seconds: f32 = time.step.as_secs_f32();
    // A section without settings neither walks nor turns.
    let settings: Option<&LocomotionSettings> = context
      .objects
      .get_records()
      .get(context.id)
      .and_then(|record: &ObjectRecord| context.config.locomotion.get(&record.section));
    let PathMove { velocity, landing } = match context.request {
      Some(MoveRequest::Go { goal, .. }) => context
        .navigation_mesh
        .zip(context.crowd.get(context.id))
        .zip(settings)
        .filter(|_| context.paths.get(context.id).is_some_and(|path| path.goal == goal))
        .and_then(|((mesh, body), settings)| {
          let view: PathView<'_> = PathView {
            mesh,
            body,
            tick: time.tick,
          };

          Self::follow(&mut context, view, settings, seconds)
        })
        .unwrap_or_default(),
      Some(MoveRequest::Hold) => {
        // It stands by request, so it does not count as blocked.
        context
          .paths
          .update_if_changed(context.id, time.tick, |path: &mut PathFollower| path.progress = None);

        PathMove::default()
      }
      None => {
        context.paths.remove(context.id);

        PathMove::default()
      }
    };
    let rotation_rate: f32 = settings.map_or(0.0, |settings| settings.rotation_rate);
    let way: Vec3 = context.focus.map_or(velocity, |focus| focus - place.position);

    Some(SteeringOutput {
      velocity,
      landing,
      heading: Self::turn(
        MovementHeading::of_angles(place.direction),
        way,
        rotation_rate * seconds,
      ),
    })
  }

  /// Follows the path of the context's creature for `seconds` and returns the move it makes.
  fn follow(
    context: &mut SteeringContext<'_>,
    view: PathView<'_>,
    settings: &LocomotionSettings,
    seconds: f32,
  ) -> Option<PathMove> {
    let velocity: Vec3 = context.velocity;
    let PathView { mesh, body, tick } = view;
    let path: &PathFollower = context.paths.get(context.id)?;
    let speed: f32 = path.goal.speed;
    let step: PathStep = path.step(view, PathAgent { velocity, settings }, seconds);
    let progress: Option<PathProgress> = path.find_progress(view, &step);
    let is_blocked: bool = path.is_blocked(tick);
    let landing: Option<Vec3> = step
      .landing
      .filter(|landing| BodyContact::is_landing_free(context.crowd, body, *landing));
    let passed: usize = step.passed + usize::from(landing.is_some());

    if (passed > 0 || path.status != step.status || path.progress != progress)
      && let Some(mut path) = context.paths.get_mut(context.id, tick)
    {
      path.turns.drain(..passed);
      path.status = step.status;
      path.progress = progress;
    }

    let distance: f32 = step.way.length();

    if distance == 0.0 {
      return Some(PathMove {
        landing,
        ..PathMove::default()
      });
    }

    let neighbours: Vec<&CrowdBody> = Self::find_neighbours(context, body.position);
    let around: AvoidanceContext<'_> = AvoidanceContext {
      mesh,
      body,
      ground: body.location?,
      neighbours: &neighbours,
      turn_distance: distance,
      is_impatient: is_blocked,
    };
    let picked: Vec3 = VelocitySampler::sample(around, step.way * (speed.min(step.speed_limit) / distance));
    let picked_speed: f32 = picked.length();

    if picked_speed == 0.0 {
      return Some(PathMove::default());
    }

    let speed: f32 = settings
      .accelerate(velocity, picked, picked_speed, seconds)
      .min(step.speed_limit);

    Some(PathMove {
      velocity: BodyContact::limit(around, picked * (speed * seconds / picked_speed)) / seconds,
      landing: None,
    })
  }

  /// Returns the others nearest to the context's creature at `position`, the nearest first.
  fn find_neighbours<'a>(context: &SteeringContext<'a>, position: Vec3) -> Vec<&'a CrowdBody> {
    let crowd: &'a Crowd = context.crowd;
    let mut nearest: Vec<(f32, &CrowdBody)> = Vec::with_capacity(Self::MOST_NEIGHBOURS + 1);

    for other in crowd.find_near(position, Self::NEIGHBOUR_DISTANCE) {
      let distance: f32 = (other.position - position).with_y(0.0).length_squared();
      let is_nearer = |than: &(f32, &CrowdBody)| (distance, other.id) < (than.0, than.1.id);

      if other.id == context.id || nearest.len() == Self::MOST_NEIGHBOURS && !nearest.last().is_some_and(is_nearer) {
        continue;
      }

      let place: usize = nearest
        .iter()
        .rposition(|kept| !is_nearer(kept))
        .map_or(0, |last| last + 1);

      nearest.insert(place, (distance, other));
      nearest.truncate(Self::MOST_NEIGHBOURS);
    }

    nearest.into_iter().map(|(_, other)| other).collect()
  }

  /// Returns `heading` turned the short way toward `way` in the level's plane by at most `most` radians, or unchanged
  /// for a vertical or zero `way`.
  ///
  /// It uses only basic float operations and `ObjectPlace::get_facing`, so it repeats on every platform.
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

/// Move of a creature along its path in one tick. It stands by default.
#[derive(Clone, Copy, Debug, Default)]
struct PathMove {
  velocity: Vec3,
  /// Ground it steps down to off a ledge.
  landing: Option<Vec3>,
}
