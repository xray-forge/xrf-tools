use serde::Serialize;
use xrf_game_contract::CreatureType;
use xrf_game_serialization::StateSerialize;

use crate::motion::creature_cycle::CreatureCycle;

/// Kind of an animated body. A stalker animates its legs, torso and head separately, and a monster its whole body.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, StateSerialize)]
#[serde(rename_all = "snake_case")]
pub enum CreatureKind {
  #[state(tag = 0)]
  Stalker,
  #[state(tag = 1)]
  Monster,
}

impl CreatureKind {
  /// Motions of a stalker's legs, torso and head for each cycle, unarmed and at ease, as X-Ray's
  /// `stalker_animation_names.cpp` composes them.
  const STALKER_MOTIONS: [[&'static str; 3]; 3] = [
    ["norm_idle_0", "norm_torso_0_idle_0", "head_idle_0"],
    ["norm_walk_fwd_0", "norm_torso_0_walk_0", "head_idle_0"],
    ["norm_run_fwd_0", "norm_torso_0_run_0", "head_idle_0"],
  ];

  /// Whole-body motion of a monster for each cycle, the first of its stand chain (`eAnimStandIdle` and later).
  const MONSTER_MOTIONS: [[&'static str; 1]; 3] = [["stand_idle_0"], ["stand_walk_fwd_0"], ["stand_run_fwd_0"]];

  /// Death motion of a stalker whose section names none. X-Ray leaves such a stalker to a ragdoll. This is the fall
  /// from the stalker library.
  const STALKER_DEATH: &'static str = "norm_death_0";

  /// Death motion of a monster, the first of its `eAnimDie` chain (`stand_die_`). X-Ray registers it but never plays
  /// it.
  const MONSTER_DEATH: &'static str = "stand_die_0";

  /// Pose of a dead monster that lacks `stand_die_0`. X-Ray plays it for a monster that is spawned dead.
  const MONSTER_DEATH_FALLBACK: &'static str = "death_init";

  /// Motions by which a stalker gets up from its face, its side and its back.
  const STALKER_GET_UPS: [&'static str; 3] = ["wounded_3_out", "wounded_2_out", "waunded_1_out"];

  /// Motions by which monsters get up from lying, sleeping and sitting. Each visual holds only some of them.
  const MONSTER_GET_UPS: [&'static str; 4] = [
    "lie_stand_up_0",
    "sleep_to_stand_0",
    "sit_stand_up_0",
    "sleep_stand_up_0",
  ];

  /// Returns the motions by which a creature of this kind gets up. A visual may hold some of them or none.
  pub const fn get_get_ups(self) -> &'static [&'static str] {
    match self {
      Self::Stalker => &Self::STALKER_GET_UPS,
      Self::Monster => &Self::MONSTER_GET_UPS,
    }
  }

  /// Returns the motions of this kind for a cycle by speed, one for each partition. The list is empty for a cycle that
  /// names its own motion.
  pub const fn get_motions(self, cycle: &CreatureCycle) -> &'static [&'static str] {
    let index: usize = match cycle {
      CreatureCycle::Idle => 0,
      CreatureCycle::Walk => 1,
      CreatureCycle::Run => 2,
      CreatureCycle::Death(_) | CreatureCycle::Stagger(_) => return &[],
    };

    match self {
      Self::Stalker => &Self::STALKER_MOTIONS[index],
      Self::Monster => &Self::MONSTER_MOTIONS[index],
    }
  }

  /// Returns the death motion of this kind where the section names none.
  pub const fn get_death_motion(self) -> &'static str {
    match self {
      Self::Stalker => Self::STALKER_DEATH,
      Self::Monster => Self::MONSTER_DEATH,
    }
  }

  /// Returns the motion played in place of a death motion that the visual lacks.
  pub const fn get_death_fallback(self) -> &'static str {
    match self {
      Self::Stalker => Self::STALKER_DEATH,
      Self::Monster => Self::MONSTER_DEATH_FALLBACK,
    }
  }

  /// Returns the kind of a creature of `type`, or `None` for anything but a stalker or monster.
  pub const fn of_type(r#type: CreatureType) -> Option<Self> {
    match r#type {
      CreatureType::Stalker => Some(Self::Stalker),
      CreatureType::Monster => Some(Self::Monster),
      CreatureType::Actor | CreatureType::Critter | CreatureType::Phantom => None,
    }
  }
}
