use std::sync::Arc;

use xrf_game_animation::CreatureKind;
use xrf_game_body::{BodyFit, BodyModel, BodyRagdoll};
use xrf_game_collision::{CreatureShape, CreatureShapes, Obstacles};
use xrf_game_loop::LoopTime;
use xrf_game_movement::{GetUp, Knockdown, KnockdownBodies};
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_math::glam::{Mat4, Quat, Vec3};
use xrf_physics::{CharacterControllerSettings, ObstaclePlace, RagdollShape, RigidBodyState, StillBody};

use crate::body::creature_poser::CreaturePoser;

/// Creatures' bodies as they fall: the ragdolls their visuals make, posed by the motions they play, and the obstacles
/// around them.
pub(crate) struct GameKnockdownBodies<'a> {
  pub(crate) poser: CreaturePoser<'a>,
  pub(crate) obstacles: &'a Obstacles,
  pub(crate) creatures: &'a CreatureShapes,
  /// The player while it stands, whom the obstacles leave out; `None` while it is down.
  pub(crate) player: Option<ObjectId>,
}

impl GameKnockdownBodies<'_> {
  /// Seconds a body with no motion of its own to get up by straightens up over.
  const STRAIGHTEN_TIME: f32 = 0.8;

  fn find_model(&self, id: ObjectId) -> Option<&BodyModel> {
    self.poser.bodies.get(id).map(|body| &*body.model)
  }

  fn find_body_ragdoll(&self, id: ObjectId) -> Option<&BodyRagdoll> {
    self.find_model(id)?.get_ragdoll().ok()
  }

  /// Returns the part of creature `id`'s ragdoll its bone of `name` is of.
  pub(crate) fn find_part(&self, id: ObjectId, name: &str) -> Option<usize> {
    self.find_model(id)?.find_part(name)
  }

  /// The form creature `id` stands in; `None` for one of no form.
  fn find_shape(&self, objects: &ObjectRegistry, id: ObjectId) -> Option<&CreatureShape> {
    self.creatures.find(&objects.get_records().get(id)?.section)
  }
}

impl KnockdownBodies for GameKnockdownBodies<'_> {
  fn find_ragdoll(&self, id: ObjectId) -> Option<&RagdollShape> {
    self.find_body_ragdoll(id).map(BodyRagdoll::get_shape)
  }

  fn find_parts(&self, objects: &ObjectRegistry, id: ObjectId, down: Option<&Knockdown>) -> Vec<RigidBodyState> {
    let Some(ragdoll) = self.find_body_ragdoll(id) else {
      return Vec::new();
    };
    let LoopTime { tick, step } = self.poser.time;
    let before: CreaturePoser<'_> = CreaturePoser {
      time: LoopTime {
        tick: tick.saturating_sub(1),
        step,
      },
      ..self.poser
    };
    let (Some(from), Some(to)) = (
      before.find_bones(objects, id, down),
      self.poser.find_bones(objects, id, down),
    ) else {
      return Vec::new();
    };

    ragdoll.get_shape().find_motion(
      &ragdoll.find_places(&from),
      &ragdoll.find_places(&to),
      step.as_secs_f32(),
    )
  }

  fn list_get_ups(&self, id: ObjectId, parts: &[RigidBodyState]) -> Vec<GetUp> {
    let (Some(model), Some(ragdoll)) = (self.find_model(id), self.find_body_ragdoll(id)) else {
      return Vec::new();
    };
    let kind: Option<CreatureKind> = self.poser.motions.get(id).map(|motion| motion.kind);
    let motions: &[&str] = kind.map_or(&[], CreatureKind::get_get_ups);
    let mut found: Vec<(f32, GetUp)> = motions
      .iter()
      .filter_map(|motion| Some((Some(*motion), model.find_motion_length(motion)?)))
      .chain([(None, Self::STRAIGHTEN_TIME)])
      .map(|(motion, seconds)| {
        let bones: Vec<Mat4> = self.poser.pose_rise(model, id, motion);
        let BodyFit { position, yaw, apart } = ragdoll.fit(&bones, parts);

        (
          // It straightens up only where it has no motion.
          if motion.is_some() { apart } else { f32::INFINITY },
          GetUp {
            motion: motion.map(Arc::from),
            position,
            yaw,
            seconds,
          },
        )
      })
      .collect();

    if found.len() > 1 {
      found.pop();
    }

    found.sort_by(|(apart, _), (other, _)| apart.total_cmp(other));

    found.into_iter().map(|(_, get_up)| get_up).collect()
  }

  fn find_character(&self, objects: &ObjectRegistry, id: ObjectId) -> Option<CharacterControllerSettings> {
    self.obstacles.find_character(self.creatures, objects, id)
  }

  fn list_still(&self, objects: &ObjectRegistry, centers: &[Vec3], reach: f32) -> Vec<StillBody<'_>> {
    let mut still: Vec<StillBody<'_>> = self.obstacles.list_near(centers, reach);

    still.extend(self.player.and_then(|player| {
      Some(StillBody {
        shape: &self.find_shape(objects, player)?.obstacle,
        place: ObstaclePlace {
          position: objects.get_place(player)?.position,
          rotation: Quat::IDENTITY,
        },
      })
    }));

    still
  }
}
