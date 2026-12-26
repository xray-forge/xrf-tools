use std::sync::Arc;

use serde::Serialize;
use xrf_spawn::ClsId;

use crate::gait::creature_gait::CreatureGait;
use crate::gait::creature_gaits::CreatureGaits;
use crate::gait::creature_kind::CreatureKind;
use crate::motion::creature_death_motions::CreatureDeathMotions;

/// What creatures' motions read and no step writes, from the creature sections as a game starts: the speeds each
/// walking section's cycles are chosen by, and the death motions each draws from.
#[derive(Clone, Debug, Default, Serialize)]
pub struct AnimationConfig {
  pub gaits: Arc<CreatureGaits>,
  pub deaths: Arc<CreatureDeathMotions>,
}

impl AnimationConfig {
  /// Returns the kind and gait an object of class `class` and section `section` walks by once online; `None` for one
  /// that plays no motions. The class is asked first: most online objects are items and props, which have no gait.
  pub fn find_gait(&self, class: &ClsId, section: &str) -> Option<(CreatureKind, &CreatureGait)> {
    let kind: CreatureKind = CreatureKind::of_class(class)?;

    Some((kind, self.gaits.get(section)?))
  }
}
