use std::sync::Arc;

use serde::Serialize;
use xray_spawn::ClsId;

use crate::gait::creature_gait::CreatureGait;
use crate::gait::creature_gaits::CreatureGaits;
use crate::gait::creature_kind::CreatureKind;
use crate::motion::creature_death_motions::CreatureDeathMotions;

/// Gaits and death motions of the creature sections, read at a game's start and never written by a step.
#[derive(Clone, Debug, Default, Serialize)]
pub struct AnimationConfig {
  pub gaits: Arc<CreatureGaits>,
  pub deaths: Arc<CreatureDeathMotions>,
}

impl AnimationConfig {
  /// Returns the kind and gait of an online object of class `class` and section `section`, or `None` for one that plays
  /// no motions. It checks the class first, because most online objects are items and props without a gait.
  pub fn find_gait(&self, class: &ClsId, section: &str) -> Option<(CreatureKind, &CreatureGait)> {
    let kind: CreatureKind = CreatureKind::of_class(class)?;

    Some((kind, self.gaits.get(section)?))
  }
}
