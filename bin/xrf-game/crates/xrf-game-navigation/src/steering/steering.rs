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

/// Turns the move and the focus picked for a creature into what it asks its body for, moving nobody: every creature
/// steers over where all stood as the tick began. It keeps no state; a creature's way to its goal is a row of the
/// world's navigation stores.
#[derive(Clone, Copy, Debug)]
pub struct Steering;

impl Steering {
  /// Distance in metres within which a creature goes round others.
  const NEIGHBOUR_DISTANCE: f32 = 6.0;

  /// Neighbours looked at, the nearest first: more than find room round the largest body.
  const MOST_NEIGHBOURS: usize = 12;

  /// Steers the context's creature at the tick of `time`: along its path to the goal asked, which the planner keeps,
  /// round whoever it would meet and never into them; standing with its path kept where asked to hold; standing with
  /// none where asked nothing. It turns to its focus, or else along its way, at its section's rotation rate. `None`
  /// for a creature with no record.
  pub fn steer(time: &LoopTime, mut context: SteeringContext<'_>) -> Option<SteeringOutput> {
    let place: ObjectPlace = context.objects.get_place(context.id)?;
    let seconds: f32 = time.step.as_secs_f32();
    // A section with no settings neither walks nor turns.
    let settings: Option<&LocomotionSettings> = context
      .objects
      .get_records()
      .get(context.id)
      .and_then(|record: &ObjectRecord| context.config.locomotion.get(&record.section));
    let velocity: Vec3 = match context.request {
      Some(MoveRequest::Go { goal, .. }) => context
        .navigation_grid
        .zip(settings)
        .filter(|_| context.paths.get(context.id).is_some_and(|path| path.goal == goal))
        .and_then(|(grid, settings)| {
          let view: PathView<'_> = PathView {
            grid,
            place: &place,
            tick: time.tick,
          };

          Self::follow(&mut context, view, settings, seconds)
        })
        .unwrap_or(Vec3::ZERO),
      Some(MoveRequest::Hold) => {
        // It stands of itself, so nobody blocks it.
        context
          .paths
          .update_if_changed(context.id, time.tick, |path: &mut PathFollower| path.progress = None);

        Vec3::ZERO
      }
      None => {
        context.paths.remove(context.id);

        Vec3::ZERO
      }
    };
    let rotation_rate: f32 = settings.map_or(0.0, |settings| settings.rotation_rate);
    let way: Vec3 = context.focus.map_or(velocity, |focus| focus - place.position);

    Some(SteeringOutput {
      velocity,
      heading: Self::turn(
        MovementHeading::of_angles(place.direction),
        way,
        rotation_rate * seconds,
      ),
    })
  }

  /// Follows the path of the context's creature for `seconds` and returns the velocity it goes at.
  fn follow(
    context: &mut SteeringContext<'_>,
    view: PathView<'_>,
    settings: &LocomotionSettings,
    seconds: f32,
  ) -> Option<Vec3> {
    let velocity: Vec3 = context.velocity;
    let path: &PathFollower = context.paths.get(context.id)?;
    let speed: f32 = path.goal.speed;
    let step: PathStep = path.step(view, PathAgent { velocity, settings }, seconds);
    let progress: Option<PathProgress> = path.find_progress(view, &step);
    let is_blocked: bool = path.is_blocked(view.tick);

    if (step.passed > 0 || path.status != step.status || path.progress != progress)
      && let Some(mut path) = context.paths.get_mut(context.id, view.tick)
    {
      path.turns.drain(..step.passed);
      path.status = step.status;
      path.progress = progress;
    }

    let distance: f32 = step.way.length();

    if distance == 0.0 {
      return Some(Vec3::ZERO);
    }

    let neighbours: Vec<&CrowdBody> = Self::find_neighbours(context, view.place.position);
    let around: AvoidanceContext<'_> = AvoidanceContext {
      grid: view.grid,
      crowd: context.crowd,
      body: context.crowd.get(context.id)?,
      neighbours: &neighbours,
      is_impatient: is_blocked,
    };
    let picked: Vec3 = VelocitySampler::sample(around, step.way * (speed.min(step.speed_limit) / distance));
    let picked_speed: f32 = picked.length();

    if picked_speed == 0.0 {
      return Some(Vec3::ZERO);
    }

    let speed: f32 = settings
      .accelerate(velocity, picked, picked_speed, seconds)
      .min(step.speed_limit);

    Some(BodyContact::limit(around, picked * (speed * seconds / picked_speed)) / seconds)
  }

  /// Returns the few others nearest to the context's creature, which stands at `position`, the nearest first.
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
