use std::sync::Arc;

use xrf_game_animation::MotionLead;
use xrf_game_loop::LoopTime;
use xrf_game_movement::{Knockdown, KnockdownStage};
use xrf_game_objects::ObjectId;
use xrf_math::glam::Mat4;

use crate::body::creature_poser::CreaturePoser;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;

impl GameState {
  /// Returns whether creature `id` falls or lies and so blocks nobody's way; `false` once it is getting up.
  pub(crate) fn is_fallen(&self, id: ObjectId) -> bool {
    self.world.stores.is_fallen(id)
  }

  /// Returns the bones of creature `id`, down or getting up, as the last tick left them; `None` when only its motion
  /// poses it.
  pub fn find_fallen_bones(&self, id: ObjectId) -> Option<Arc<[Mat4]>> {
    let GameStores {
      knockdowns,
      bodies,
      animation,
      ..
    } = &self.world.stores;
    let down: &Knockdown = knockdowns.get(id)?;

    if let Some(bones) = self.caches.get_fallen_poses().find(id, knockdowns.get_changed_tick(id)) {
      return Some(Arc::clone(bones));
    }

    CreaturePoser {
      bodies,
      motions: &animation.motions,
      time: self.progress.time.get_loop_time(),
    }
    .find_bones(&self.world.objects, id, Some(down))
    .map(Arc::from)
  }
}

impl GameStores {
  /// Returns whether creature `id` falls or lies.
  pub(crate) fn is_fallen(&self, id: ObjectId) -> bool {
    self.knockdowns.get(id).is_some_and(|down| !down.is_rising())
  }

  /// Returns the motion a fall or a stagger imposes on creature `id` at the tick of `time`, if any.
  pub(crate) fn find_motion_lead(&self, id: ObjectId, time: &LoopTime) -> Option<MotionLead> {
    match self.knockdowns.get(id).map(Knockdown::get_stage) {
      Some(KnockdownStage::Falling(_) | KnockdownStage::Lying { .. }) => Some(MotionLead::Hold),
      Some(KnockdownStage::Rising(_)) => Some(MotionLead::Stand),
      None => self
        .staggers
        .get(id)
        .and_then(|stagger| stagger.find_motion(time.tick))
        .map(|motion| MotionLead::Stagger(Arc::clone(motion))),
    }
  }
}
