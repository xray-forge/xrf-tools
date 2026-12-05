use xrf_game_objects::{StateDigest, StateHasher};
use xrf_spawn::{AlifeClass, ClsId};

use crate::motion::creature_cycle::CreatureCycle;

/// Which body a creature animates: a stalker its legs, torso and head apart, a monster its whole body.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CreatureKind {
  Stalker,
  Monster,
}

impl CreatureKind {
  /// A stalker's legs, torso and head motions for each cycle, unarmed and at ease, as `stalker_animation_names.cpp`
  /// composes them.
  const STALKER_MOTIONS: [[&'static str; 3]; 3] = [
    ["norm_idle_0", "norm_torso_0_idle_0", "head_idle_0"],
    ["norm_walk_fwd_0", "norm_torso_0_walk_0", "head_idle_0"],
    ["norm_run_fwd_0", "norm_torso_0_run_0", "head_idle_0"],
  ];

  /// A monster's whole-body motion for each cycle, the first of each in its stand chain (`eAnimStandIdle` and on).
  const MONSTER_MOTIONS: [[&'static str; 1]; 3] = [["stand_idle_0"], ["stand_walk_fwd_0"], ["stand_run_fwd_0"]];

  /// A stalker's death motion where its section draws none: monolith's stalkers fall as ragdolls, Anomaly's sections
  /// naming no `death_anims` motion, and this is the stalker library's own fall.
  const STALKER_DEATH: &'static str = "norm_death_0";

  /// A monster's death motion, the first of its `eAnimDie` chain (`stand_die_`), which monolith registers but never
  /// plays.
  const MONSTER_DEATH: &'static str = "stand_die_0";

  /// The pose a monster lacking `stand_die_0` falls to: `death_init`, which monolith plays for one spawned dead.
  const MONSTER_DEATH_FALLBACK: &'static str = "death_init";

  /// Returns the motions a creature of this kind plays for a cycle by speed, each on its own partition: a stalker's
  /// legs, torso and head, a monster's whole body. None for a death motion, which [`CreatureCycle::Death`] names.
  pub const fn get_motions(self, cycle: &CreatureCycle) -> &'static [&'static str] {
    let index: usize = match cycle {
      CreatureCycle::Idle => 0,
      CreatureCycle::Walk => 1,
      CreatureCycle::Run => 2,
      CreatureCycle::Death(_) => return &[],
    };

    match self {
      Self::Stalker => &Self::STALKER_MOTIONS[index],
      Self::Monster => &Self::MONSTER_MOTIONS[index],
    }
  }

  /// Returns the death motion a creature of this kind plays where its section draws none.
  pub const fn get_death_motion(self) -> &'static str {
    match self {
      Self::Stalker => Self::STALKER_DEATH,
      Self::Monster => Self::MONSTER_DEATH,
    }
  }

  /// Returns the motion played in place of a death motion the visual lacks.
  pub const fn get_death_fallback(self) -> &'static str {
    match self {
      Self::Stalker => Self::STALKER_DEATH,
      Self::Monster => Self::MONSTER_DEATH_FALLBACK,
    }
  }

  /// Returns the kind of a creature of server class `class`; `None` for anything but a stalker or monster.
  pub fn of_class(class: &ClsId) -> Option<Self> {
    match AlifeClass::from_cls_id(class) {
      AlifeClass::SeStalker | AlifeClass::ClearSkySeStalker => Some(Self::Stalker),
      AlifeClass::SeMonster | AlifeClass::ClearSkySeMonster => Some(Self::Monster),
      _ => None,
    }
  }
}

impl StateDigest for CreatureKind {
  fn digest(&self, hasher: &mut StateHasher) {
    hasher.write_tag(match self {
      Self::Stalker => 0,
      Self::Monster => 1,
    });
  }
}
