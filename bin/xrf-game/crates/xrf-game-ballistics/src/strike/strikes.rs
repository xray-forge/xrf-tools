use std::cmp::Ordering;

use xrf_collections::BTreeSet;
use xrf_error::XrfResult;
use xrf_game_contract::{MovementHeading, Strike};
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::flight::bullet_trajectory::BulletTrajectory;
use crate::strike::strike_context::StrikeContext;
use crate::strike::strike_target::StrikeTarget;
use crate::target::body_part::BodyPart;
use crate::target::body_ray_hit::BodyRayHit;
use crate::target::bullet_target::BulletTarget;

/// Strikes with weapons, which land at once where a bullet flies.
#[derive(Debug)]
pub struct Strikes;

impl Strikes {
  /// Returns the body parts that `strike` hits, one of each creature.
  ///
  /// The body straight ahead is hit first, where the aim meets it. Then come the others by their part nearest the aim
  /// among those whose centre is in reach, until the strike has all its targets. Each takes a share of the hit of the
  /// one before. The level stops a strike, but for the faces that let every bullet pass.
  ///
  /// xray16: `CWeaponKnife::KnifeStrike` and `SelectHitsToShot`, which fire a short bullet at each target.
  ///
  /// # Errors
  ///
  /// Returns an error when the strike is outside the physics world's range.
  pub fn find_targets(strike: &Strike, context: StrikeContext<'_>) -> XrfResult<Vec<StrikeTarget>> {
    let mut struck: BTreeSet<ObjectId> = BTreeSet::new();
    let mut targets: Vec<StrikeTarget> = Vec::new();
    let mut share: f32 = 1.0;

    for BodyPart { target, center } in Self::list_in_reach(strike, context) {
      if targets.len() >= usize::from(strike.max_targets) {
        break;
      }

      if struck.contains(&target.object) || !Self::is_way_clear(strike.aim.origin, center, context)? {
        continue;
      }

      struck.insert(target.object);
      targets.push(StrikeTarget { target, share });
      share *= strike.next_target_share;
    }

    Ok(targets)
  }

  /// Lists the body parts in reach of `strike`, the one straight ahead first and then those nearest the aim.
  fn list_in_reach(strike: &Strike, context: StrikeContext<'_>) -> Vec<BodyPart> {
    let Strike { aim, reach, .. } = strike;
    let heading: MovementHeading = MovementHeading::of(aim.direction);
    let line: Vec3 = aim.direction * reach.distance;
    let ahead: Option<BodyPart> = context
      .targets
      .cast_ray(aim.origin, line, Some(strike.striker))
      .into_iter()
      .min_by(|hit: &BodyRayHit, other| {
        hit
          .distance
          .total_cmp(&other.distance)
          .then_with(|| Self::compare(hit.target, other.target))
      })
      .map(|hit| BodyPart {
        target: hit.target,
        center: aim.origin + aim.direction * hit.distance,
      })
      .filter(|part| reach.covers(heading, part.center - aim.origin));
    let mut around: Vec<(f32, BodyPart)> = context
      .targets
      .list_parts(aim.origin, reach.distance, Some(strike.striker))
      .into_iter()
      .map(|part| (part, part.center - aim.origin))
      .filter(|(_, offset)| reach.covers(heading, *offset))
      .map(|(part, offset)| (offset.normalize_or(aim.direction).dot(aim.direction), part))
      .collect();

    around.sort_by(|(cosine, part), (other_cosine, other)| {
      other_cosine
        .total_cmp(cosine)
        .then_with(|| Self::compare(part.target, other.target))
    });

    ahead
      .into_iter()
      .chain(around.into_iter().map(|(_, part)| part))
      .collect()
  }

  /// Orders two parts that are equally near, so that one tick always gives the same targets.
  fn compare(target: BulletTarget, other: BulletTarget) -> Ordering {
    (target.object, target.bone).cmp(&(other.object, other.bone))
  }

  /// Returns whether no level face that stops a bullet lies between `start` and `end`.
  fn is_way_clear(start: Vec3, end: Vec3, context: StrikeContext<'_>) -> XrfResult<bool> {
    let line: Vec3 = end - start;

    if BulletTrajectory::is_zero(line.length_squared()) {
      return Ok(true);
    }

    Ok(
      context
        .physics
        .cast_level_ray(start, line)?
        .iter()
        .all(|hit| BulletTrajectory::is_similar(context.materials.get(hit.material).shoot_factor, 0.0)),
    )
  }
}
