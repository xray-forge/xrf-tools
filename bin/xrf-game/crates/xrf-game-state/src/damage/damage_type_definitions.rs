use std::sync::Arc;

use serde::{Serialize, Serializer};
use xrf_collections::BTreeMap;
use xrf_game_attributes::{AttributeBase, AttributeDefinition, AttributeRegistry};
use xrf_game_contract::{DamageTypeId, DamageTypes};
use xrf_game_definition::DefinitionLoader;

use crate::damage::damage_type_definition::DamageTypeDefinition;

/// Damage types of a tree's definitions, in their order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DamageTypeDefinitions {
  names: Arc<DamageTypes>,
  /// Each type at the index of its id.
  types: Vec<DamageTypeDefinition>,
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
}
