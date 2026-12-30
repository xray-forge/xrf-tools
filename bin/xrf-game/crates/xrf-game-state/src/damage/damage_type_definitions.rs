use std::sync::Arc;

use serde::{Serialize, Serializer};
use xrf_collections::BTreeMap;
use xrf_game_attributes::{AttributeBase, AttributeDefinition, AttributeRegistry};
use xrf_game_contract::{DamageTypeId, DamageTypes};
use xrf_game_definition::DefinitionLoader;
use xrf_game_health::{DamageRule, DamageRules};
use xrf_game_serialization::StateKeySpace;

use crate::damage::damage_type_definition::DamageTypeDefinition;

/// Damage types of a tree's definitions, in their order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DamageTypeDefinitions {
  names: Arc<DamageTypes>,
  /// Each type at the index of its id.
  types: Vec<DamageTypeDefinition>,
  /// Fingerprint of each type, by the same index (`DefinitionLoader::find_fingerprint`).
  fingerprints: Vec<Option<u64>>,
}

impl Serialize for DamageTypeDefinitions {
  /// Writes each type under its name, in their order.
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_map(self.names.iter().map(|(_, name)| name).zip(&self.types))
  }
}

impl DamageTypeDefinitions {
  /// Reads every damage type of `loader`.
  ///
  /// It is a failure for a type to fill an attribute of `attributes` that creatures hold no amount of.
  pub(crate) fn read(loader: &mut DefinitionLoader, attributes: &AttributeRegistry) -> Self {
    let read: BTreeMap<String, DamageTypeDefinition> = loader.read();

    for (name, damage_type) in &read {
      let filled: Option<&AttributeDefinition> = damage_type.fills.and_then(|id| attributes.get(id));

      if let Some(AttributeDefinition { name: filled, base, .. }) = filled
        && !matches!(base, AttributeBase::Stored { .. })
      {
        loader.push_failure::<DamageTypeDefinition>(
          name,
          "fills",
          format!("is '{filled}', which a hit cannot add to: it adds to 'satiety', 'radiation' or 'alcohol'"),
        );
      }
    }

    let mut ordered: Vec<(String, DamageTypeDefinition)> = read.into_iter().collect();

    // The names are in order already, and the sort keeps them so where types share a place.
    ordered.sort_by_key(|(_, damage_type)| damage_type.order);

    let (names, types): (Vec<String>, Vec<DamageTypeDefinition>) = ordered.into_iter().unzip();

    Self {
      fingerprints: names
        .iter()
        .map(|name| loader.find_fingerprint::<DamageTypeDefinition>(name))
        .collect(),
      names: Arc::new(DamageTypes::new(names)),
      types,
    }
  }

  /// Returns the names of the types with their ids.
  pub fn get_names(&self) -> &Arc<DamageTypes> {
    &self.names
  }

  /// Returns the type `id`, or `None` for the id of another game.
  pub fn get(&self, id: DamageTypeId) -> Option<&DamageTypeDefinition> {
    self.types.get(id.get_index())
  }

  /// Returns the types as health takes their hits, with the attributes of `attributes` that change them:
  /// `immunity_<type>`, and `protection_<type>` for a type that fills an attribute.
  ///
  /// X-Ray also takes a booster's protection off its telepatic and chemical burn hits (`ConditionHit`), which this game
  /// does not model yet.
  pub fn get_rules(&self, attributes: &AttributeRegistry) -> DamageRules {
    DamageRules::new(self.names.iter().zip(&self.types).map(|((id, name), definition)| {
      let DamageTypeDefinition {
        order: _,
        armor,
        armor_share,
        takes_health,
        takes_stamina,
        fills,
        is_bone_scaled,
        opens_wound,
        stops_player: _,
        push: _,
      } = *definition;

      DamageRule {
        id,
        name: String::from(name),
        armor,
        armor_share,
        takes_health,
        takes_stamina,
        fills,
        is_bone_scaled,
        opens_wound,
        immunity: attributes.find(&format!("immunity_{name}")),
        protection: fills.and_then(|_| attributes.find(&format!("protection_{name}"))),
      }
    }))
  }
}

impl StateKeySpace for DamageTypeDefinitions {
  fn get_space(&self) -> &'static str {
    DamageTypeId::SPACE
  }

  fn find_key(&self, index: u32) -> Option<&str> {
    self
      .names
      .iter()
      .nth(usize::try_from(index).ok()?)
      .map(|(_, name)| name)
  }

  fn find_index(&self, key: &str) -> Option<u32> {
    u32::try_from(self.names.find(key)?.get_index()).ok()
  }

  fn find_fingerprint(&self, index: u32) -> Option<u64> {
    self.fingerprints.get(usize::try_from(index).ok()?).copied()?
  }

  fn get_count(&self) -> u32 {
    // Ids are `u32`, so a table never holds more entries.
    u32::try_from(self.names.len()).unwrap_or(u32::MAX)
  }
}
