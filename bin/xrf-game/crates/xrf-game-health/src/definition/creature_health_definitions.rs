use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_game_contract::{BoneGroupCheck, CreatureType};
use xrf_game_definition::DefinitionLoader;

use crate::definition::creature_health_definition::CreatureHealthDefinition;
use crate::definition::defined_creature::DefinedCreature;
use crate::definition::hit_immunities::HitImmunities;

/// Creature health and hit immunity definitions of a game, by name.
#[derive(Clone, Debug, Default)]
pub struct CreatureHealthDefinitions {
  healths: BTreeMap<String, Arc<CreatureHealthDefinition>>,
  immunities: BTreeMap<String, Arc<HitImmunities>>,
}

impl CreatureHealthDefinitions {
  /// Reads both kinds of definition from `loader`.
  ///
  /// Reports a failure for a zone over no bone, and for a bone in two zones.
  pub fn read(loader: &mut DefinitionLoader) -> Self {
    let healths: BTreeMap<String, Arc<CreatureHealthDefinition>> = loader.read_shared();

    for (name, health) in &healths {
      BoneGroupCheck {
        name,
        path: "hit_scales.zones",
      }
      .run::<CreatureHealthDefinition>(loader, health.hit_scales.zones.iter().map(|zone| zone.bones.as_slice()));
    }

    Self {
      healths,
      immunities: loader.read_shared(),
    }
  }

  /// Returns the immunities `name`, or `None` for a name that nothing declares.
  pub fn find_immunities(&self, name: &str) -> Option<&Arc<HitImmunities>> {
    self.immunities.get(name)
  }

  /// Returns the creature of `type` with `health` and `immunities`, or `None` if either is not defined, which its
  /// loader reports. Without immunities it takes every damage type in full.
  pub fn find(&self, r#type: CreatureType, health: &str, immunities: Option<&str>) -> Option<DefinedCreature> {
    Some(DefinedCreature {
      r#type,
      health: Arc::clone(self.healths.get(health)?),
      immunities: match immunities {
        Some(immunities) => Arc::clone(self.immunities.get(immunities)?),
        None => Arc::default(),
      },
    })
  }
}
