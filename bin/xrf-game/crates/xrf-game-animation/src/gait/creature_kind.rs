use xrf_game_archive::Archived;
use xrf_spawn::{AlifeClass, ClsId};

use crate::motion::creature_cycle::CreatureCycle;

/// Which body a creature animates: a stalker its legs, torso and head apart, a monster its whole body.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Archived)]
pub enum CreatureKind {
  #[archived(tag = 0)]
  Stalker,
  #[archived(tag = 1)]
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

  /// A stalker's death motion where its section draws none, as one naming no `death_anims` motion, which the engine
  /// leaves to a ragdoll: the stalker library's own fall.
  const STALKER_DEATH: &'static str = "norm_death_0";

  /// A monster's death motion, the first of its `eAnimDie` chain (`stand_die_`), which the engine registers but never
  /// plays.
  const MONSTER_DEATH: &'static str = "stand_die_0";

  /// The pose a monster lacking `stand_die_0` falls to: `death_init`, which the engine plays for one spawned dead.
  const MONSTER_DEATH_FALLBACK: &'static str = "death_init";

  /// The motions a stalker gets up by from its face, its side and its back.
  const STALKER_GET_UPS: [&'static str; 3] = ["wounded_3_out", "wounded_2_out", "waunded_1_out"];

  /// The motions monsters get up by, each kind's visual holding the one of its own: from lying, sleep and sitting.
  const MONSTER_GET_UPS: [&'static str; 4] = [
    "lie_stand_up_0",
    "sleep_to_stand_0",
    "sit_stand_up_0",
    "sleep_stand_up_0",
  ];

  /// Returns the motions a creature of this kind gets up by, of which a visual holds some or none.
  pub const fn get_get_ups(self) -> &'static [&'static str] {
    match self {
      Self::Stalker => &Self::STALKER_GET_UPS,
      Self::Monster => &Self::MONSTER_GET_UPS,
    }
  }

  /// Returns the motions a creature of this kind plays for a cycle by speed, each on its own partition: a stalker's
  /// legs, torso and head, a monster's whole body. None for a cycle that names its own motion.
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
