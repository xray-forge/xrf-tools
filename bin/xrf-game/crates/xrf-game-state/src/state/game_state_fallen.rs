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
  /// Whether creature `id` is off its feet, standing in nobody's way: falling or lying, and up again once it gets up.
  pub(crate) fn is_fallen(&self, id: ObjectId) -> bool {
    self.world.stores.is_fallen(id)
  }

  /// Returns the bones of creature `id` off its feet or getting up, as the last tick left them; `None` for one its
  /// motion alone poses.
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
  /// Whether creature `id` falls or lies.
  pub(crate) fn is_fallen(&self, id: ObjectId) -> bool {
    self.knockdowns.get(id).is_some_and(|down| !down.is_rising())
  }

  /// Returns what a fall or a stagger has creature `id` play at the tick of `time`; `None` for one free of both.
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
