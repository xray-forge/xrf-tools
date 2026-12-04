use std::sync::Arc;

use xrf_world::{WorldHostCycle, WorldObjectKey};

use crate::visual::game_creature_gait::GameCreatureGait;
use crate::visual::game_creature_kind::GameCreatureKind;
use crate::visual::game_idle_poses::GameIdlePoses;

/// The cycles a creature that walks plays by how fast it moves, standing, walking or running, one `Arc` per motion.
/// A stalker plays its legs, torso and head apart, unarmed and at ease, as `stalker_animation_names.cpp` composes their
/// names (`norm_walk_fwd_0`, `norm_torso_0_walk_0`, `head_idle_0`), each at its own speed. A monster plays its whole
/// body in the stand chain (`stand_walk_fwd_0`), scaled to how fast it moves against its section's speed as
/// `CControlAnimationBase` scales it, at least half again as fast below half speed.
pub(crate) struct GameCreatureCycles {
  stalker_legs: [Arc<str>; 3],
  stalker_torso: [Arc<str>; 3],
  stalker_head: Arc<str>,
  monster: [Arc<str>; 3],
}

impl GameCreatureCycles {
  /// Speed below which a creature stands, in metres a second. X-Ray's stalker stands below `EPS_L`; between two ticks a
  /// creature settling on the ground creeps faster than that, so this is wider.
  pub(crate) const STANDING_SPEED: f32 = 0.1;

  /// Rate below which a monster's cycle plays half again as fast, `CControlAnimationBase::update_anim_speed`.
  const SLOW_MONSTER_RATE: f32 = 0.5;

  pub(crate) fn new() -> Self {
    Self {
      stalker_legs: ["norm_idle_0", "norm_walk_fwd_0", "norm_run_fwd_0"].map(Arc::from),
      stalker_torso: [GameIdlePoses::STALKER, "norm_torso_0_walk_0", "norm_torso_0_run_0"].map(Arc::from),
      stalker_head: Arc::from("head_idle_0"),
      monster: [GameIdlePoses::MONSTER, "stand_walk_fwd_0", "stand_run_fwd_0"].map(Arc::from),
    }
  }

  /// Appends the cycles `key` plays moving at `speed` metres a second with `gait`: standing below
  /// [`Self::STANDING_SPEED`], else walking up to halfway between its walking and running speeds, else running.
  pub(crate) fn append(
    &self,
    key: WorldObjectKey,
    (gait, speed): (&GameCreatureGait, f32),
    cycles: &mut Vec<WorldHostCycle>,
  ) {
    let pace: usize = if speed < Self::STANDING_SPEED {
      0
    } else if speed < f32::midpoint(gait.walk_speed, gait.run_speed) {
      1
    } else {
      2
    };
    let mut play = |motion: &Arc<str>, rate: f32| {
      cycles.push(WorldHostCycle {
        key,
        motion: Arc::clone(motion),
        fallback: None,
        rate,
        play: 0,
      });
    };

    match gait.kind {
      GameCreatureKind::Stalker => {
        play(&self.stalker_legs[pace], 1.0);
        play(&self.stalker_torso[pace], 1.0);
        play(&self.stalker_head, 1.0);
      }
      GameCreatureKind::Monster => {
        let rate: f32 = match pace {
          0 => 1.0,
          1 => speed / gait.walk_speed,
          _ => speed / gait.run_speed,
        };
        let rate: f32 = if rate < Self::SLOW_MONSTER_RATE {
          rate + Self::SLOW_MONSTER_RATE
        } else {
          rate
        };

        play(&self.monster[pace], rate);
      }
    }
  }
}
