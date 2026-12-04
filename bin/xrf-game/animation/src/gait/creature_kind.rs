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

  /// Returns the motions a creature of this kind plays for `cycle`, each on its own partition: a stalker's legs, torso
  /// and head, a monster's whole body.
  pub const fn get_motions(self, cycle: CreatureCycle) -> &'static [&'static str] {
    let index: usize = match cycle {
      CreatureCycle::Idle => 0,
      CreatureCycle::Walk => 1,
      CreatureCycle::Run => 2,
    };

    match self {
      Self::Stalker => &Self::STALKER_MOTIONS[index],
      Self::Monster => &Self::MONSTER_MOTIONS[index],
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
