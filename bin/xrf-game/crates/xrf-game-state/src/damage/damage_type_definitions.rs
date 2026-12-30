use std::borrow::Cow;
use std::sync::Arc;

use serde::{Serialize, Serializer};
use xrf_collections::BTreeMap;
use xrf_game_attributes::{AttributeBase, AttributeDefinition, AttributeRange, AttributeRegistry};
use xrf_game_contract::{DamageTypeId, DamageTypes, HitKind};
use xrf_game_definition::DefinitionLoader;
use xrf_game_health::{DamageRule, DamageRules};
use xrf_game_movement::KnockbackRule;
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
  /// Start of the name of the attribute that is a creature's immunity to a type.
  const IMMUNITY: &str = "immunity_";
  /// Start of the name of the attribute that is a creature's protection from a type.
  const PROTECTION: &str = "protection_";

  /// Reads every damage type of `loader`, and adds to `attributes` the immunity to it and the protection from it.
  ///
  /// A type that does not read has its attributes too, so the effects that name them are not reported beside it.
  ///
  /// It is a failure for a type to fill an attribute that the game lacks, or that creatures hold no amount of.
  pub(crate) fn read(loader: &mut DefinitionLoader, attributes: &mut AttributeRegistry) -> Self {
    for name in loader.list_names::<DamageTypeDefinition>() {
      Self::declare_attributes(name, attributes);
    }

    let read: BTreeMap<String, DamageTypeDefinition> = loader.read();

    for (name, damage_type) in &read {
      let Some(filled) = &damage_type.fills else {
        continue;
      };
      let problem: Option<String> = match attributes.resolve(filled) {
        Ok(id) => (!attributes
          .get(id)
          .is_some_and(|known| matches!(known.base, AttributeBase::Stored { .. })))
        .then(|| {
          let filled: &str = filled.as_str();

          format!("is '{filled}', which a hit cannot add to: it adds to 'satiety', 'radiation' or 'alcohol'")
        }),
        Err(message) => Some(message),
      };

      if let Some(problem) = problem {
        loader.push_failure::<DamageTypeDefinition>(name, "fills", problem);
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

  /// Returns the rule by which a hit of `kind` moves the body it strikes. A hit of an undeclared type moves nobody.
  pub(crate) fn get_knockback(&self, kind: HitKind) -> KnockbackRule {
    self
      .names
      .find(kind.get_damage_type())
      .and_then(|id| self.get(id))
      .map_or(KnockbackRule::NONE, |definition| KnockbackRule {
        push: definition.push,
        stops_player: definition.stops_player,
      })
  }

  /// Returns the types as health takes their hits, with the attributes of `attributes`, the registry they were read
  /// with. A type has its protection only if it fills an attribute.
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
      } = definition;

      DamageRule {
        id,
        name: String::from(name),
        armor: *armor,
        armor_share: *armor_share,
        takes_health: *takes_health,
        takes_stamina: *takes_stamina,
        fills: fills.as_ref().and_then(|filled| attributes.find(filled.as_str())),
        is_bone_scaled: *is_bone_scaled,
        opens_wound: *opens_wound,
        immunity: attributes.find(&format!("{}{name}", Self::IMMUNITY)),
        protection: fills
          .as_ref()
          .and_then(|_| attributes.find(&format!("{}{name}", Self::PROTECTION))),
      }
    }))
  }

  /// Adds the attributes of the damage type `name` to `attributes`.
  ///
  /// An immunity never falls below 0, so a boost past it makes a hit harmless. X-Ray's `GetHitImmunity() - boost` has
  /// no limit and would heal.
  fn declare_attributes(name: &str, attributes: &mut AttributeRegistry) {
    let declared: [(&str, &'static str, AttributeRange); 2] = [
      (
        Self::IMMUNITY,
        "Factor on the power of hits of a damage type",
        AttributeRange::NON_NEGATIVE,
      ),
      (
        Self::PROTECTION,
        "Amount taken off the power of hits of a damage type",
        AttributeRange::ANY,
      ),
    ];

    for (start, help, range) in declared {
      // No other attribute starts so, so the name is free.
      attributes.declare(AttributeDefinition {
        name: Cow::Owned(format!("{start}{name}")),
        help,
        base: AttributeBase::Configured,
        range,
      });
    }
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
