use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_game_definition::DefinitionLoader;

use crate::definition::bone_group_check::BoneGroupCheck;
use crate::definition::creature_health_definition::CreatureHealthDefinition;
use crate::definition::defined_creature::DefinedCreature;
use crate::definition::hit_immunities::HitImmunities;

/// Every creature health and every hit immunities a game knows by name, for the creatures naming them.
#[derive(Clone, Debug, Default)]
pub struct CreatureHealthDefinitions {
  healths: BTreeMap<String, Arc<CreatureHealthDefinition>>,
  immunities: BTreeMap<String, Arc<HitImmunities>>,
}

impl CreatureHealthDefinitions {
  /// Reads both kinds of `loader`.
  ///
  /// A zone over no bone is a failure, as is a bone in two zones.
  pub fn read(loader: &mut DefinitionLoader) -> Self {
    let healths: BTreeMap<String, CreatureHealthDefinition> = loader.read::<CreatureHealthDefinition>();

    for (name, health) in &healths {
      BoneGroupCheck {
        name,
        path: "hit_scales.zones",
      }
      .run::<CreatureHealthDefinition>(loader, health.hit_scales.zones.iter().map(|zone| zone.bones.as_slice()));
    }

    Self {
      healths: Self::share(healths),
      immunities: Self::share(loader.read::<HitImmunities>()),
    }
  }

  /// Returns the creature of `health` and `immunities`, one of no immunities taking every kind of hit whole; `None`
  /// where nothing declares either, which its loader fails.
  pub fn find(&self, health: &str, immunities: Option<&str>) -> Option<DefinedCreature> {
    Some(DefinedCreature {
      health: Arc::clone(self.healths.get(health)?),
      immunities: match immunities {
        Some(immunities) => Arc::clone(self.immunities.get(immunities)?),
        None => Arc::default(),
      },
    })
  }

  fn share<T>(definitions: BTreeMap<String, T>) -> BTreeMap<String, Arc<T>> {
    definitions
      .into_iter()
      .map(|(name, definition)| (name, Arc::new(definition)))
      .collect()
  }
}
