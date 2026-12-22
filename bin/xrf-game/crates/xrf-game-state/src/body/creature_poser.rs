use xrf_game_animation::{CreatureCycle, CreatureKind, CreatureMotion};
use xrf_game_body::{BodyModel, BodyRagdoll, CreatureBodies, PoseClip, PoseSampler};
use xrf_game_loop::LoopTime;
use xrf_game_movement::{Knockdown, KnockdownRise, KnockdownStage};
use xrf_game_objects::{ObjectId, ObjectPlace, ObjectRegistry};
use xrf_game_world::{Online, Store};
use xrf_math::glam::{Mat4, Vec3};

/// Where creatures' bones stand at a tick, the one rule bullets, falls and presentation see a body by: at the motion
/// it plays where its record stands, as its ragdoll fell, or between the two as it gets up.
#[derive(Clone, Copy)]
pub(crate) struct CreaturePoser<'a> {
  pub(crate) bodies: &'a CreatureBodies,
  pub(crate) motions: &'a Store<CreatureMotion, Online>,
  /// The tick the skeletons pose at.
  pub(crate) time: LoopTime,
}

impl CreaturePoser<'_> {
  /// Seconds over which a body getting up goes from how it lay into its motion.
  const SETTLE_TIME: f32 = 0.3;

  /// Seconds before its end over which the motion it gets up by goes into its stand.
  const STAND_TIME: f32 = 0.6;

  /// Returns every bone of creature `id` in engine-space world terms, by bone index, lying as `down` where it is off
  /// its feet; `None` for one without a body or a record.
  pub(crate) fn find_bones(
    self,
    objects: &ObjectRegistry,
    id: ObjectId,
    down: Option<&Knockdown>,
  ) -> Option<Vec<Mat4>> {
    let model: &BodyModel = &self.bodies.get(id)?.model;
    let place: ObjectPlace = objects.get_place(id)?;
    let standing: Vec<Mat4> = model.pose(&self.get_sampler(id), place.position, place.direction);

    let (Some(down), Ok(ragdoll)) = (down, model.get_ragdoll()) else {
      return Some(standing);
    };
    // Its fingers and face stay as its motion left them.
    let lying: Vec<Mat4> = ragdoll.pose(&down.list_parts(), &standing);

    Some(match down.get_stage() {
      KnockdownStage::Falling(_) | KnockdownStage::Lying { .. } => lying,
      KnockdownStage::Rising(rise) => match &rise.motion {
        None => Self::blend(ragdoll, lying, standing, rise.get_progress(self.time.tick)),
        Some(motion) => {
          let step: f32 = self.time.step.as_secs_f32();
          let KnockdownRise { since, until, .. } = rise;
          let played: f32 = self.time.tick.saturating_sub(*since) as f32 * step;
          let left: f32 = until.saturating_sub(self.time.tick) as f32 * step;
          let rising: Vec<Mat4> = model.pose(
            &self.get_rise_sampler(id, motion, played),
            place.position,
            place.direction,
          );
          let rising: Vec<Mat4> = Self::blend(ragdoll, lying, rising, played / Self::SETTLE_TIME);

          Self::blend(ragdoll, rising, standing, 1.0 - left / Self::STAND_TIME)
        }
      },
    })
  }

  /// Returns the bones of creature `id`'s `model` as it begins to get up by `motion`, or stands by none, at the origin
  /// facing `+z`.
  pub(crate) fn pose_rise(self, model: &BodyModel, id: ObjectId, motion: Option<&str>) -> Vec<Mat4> {
    let sampler: PoseSampler<'_> = match motion {
      Some(motion) => self.get_rise_sampler(id, motion, 0.0),
      None => self.get_sampler(id),
    };

    model.pose(&sampler, Vec3::ZERO, Vec3::ZERO)
  }

  /// The motion creature `id` plays and how far it played; the stand of a man at ease for one that plays none, as the
  /// player's body, which no motion moves.
  fn get_sampler(&self, id: ObjectId) -> PoseSampler<'_> {
    match self.motions.get(id) {
      Some(motion) => PoseSampler {
        clips: motion
          .get_motions()
          .into_iter()
          .map(|(name, fallback)| PoseClip { name, fallback })
          .collect(),
        played: motion.get_played(self.time.tick, self.time.step),
      },
      None => PoseSampler {
        clips: Self::list_stand_clips(CreatureKind::Stalker),
        played: 0.0,
      },
    }
  }

  /// `motion`, by which creature `id` gets up, `played` seconds in, its stand under it for the partitions it leaves
  /// free.
  fn get_rise_sampler<'b>(&self, id: ObjectId, motion: &'b str, played: f32) -> PoseSampler<'b> {
    let kind: CreatureKind = self.motions.get(id).map_or(CreatureKind::Stalker, |motion| motion.kind);
    let mut clips: Vec<PoseClip<'b>> = vec![PoseClip {
      name: motion,
      fallback: None,
    }];

    clips.extend(Self::list_stand_clips(kind));

    PoseSampler { clips, played }
  }

  fn list_stand_clips(kind: CreatureKind) -> Vec<PoseClip<'static>> {
    kind
      .get_motions(&CreatureCycle::Idle)
      .iter()
      .map(|name| PoseClip { name, fallback: None })
      .collect()
  }

  /// `share` of the way from `from` to `to`, setting off and arriving gently.
  fn blend(ragdoll: &BodyRagdoll, from: Vec<Mat4>, to: Vec<Mat4>, share: f32) -> Vec<Mat4> {
    if share <= 0.0 {
      from
    } else if share >= 1.0 {
      to
    } else {
      ragdoll.blend(&from, &to, share * share * (3.0 - 2.0 * share))
    }
  }
}
