use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_game_contract::{BodyZones, BoneGroup, CreatureType};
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
  /// Reads both kinds of definition from `loader`, with the bones that groups of hit scales have of `zones`.
  ///
  /// Reports a failure for a group without bones, and for a bone in two groups.
  pub fn read(loader: &mut DefinitionLoader, zones: &BodyZones) -> Self {
    let mut healths: BTreeMap<String, CreatureHealthDefinition> = loader.read();

    for (name, health) in &mut healths {
      zones.fill::<CreatureHealthDefinition>(
        loader,
        name,
        "hit_scales.groups",
        health.hit_scales.groups.iter_mut().map(|group| BoneGroup {
          zones: &group.zones,
          bones: &mut group.bones,
        }),
      );
    }

    Self {
      healths: healths
        .into_iter()
        .map(|(name, health)| (name, Arc::new(health)))
        .collect(),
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
