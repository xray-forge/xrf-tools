use std::borrow::Cow;
use std::sync::Arc;

use serde::{Serialize, Serializer};
use xrf_collections::BTreeMap;
use xrf_game_attributes::{AttributeBase, AttributeDefinition, AttributeId, AttributeRange, AttributeRegistry};
use xrf_game_contract::{DamageTypeId, DamageTypes};
use xrf_game_definition::{DefinitionLoader, DefinitionTable};
use xrf_game_health::{DamageRule, DamageRules};
use xrf_game_movement::KnockbackRule;
use xrf_game_serialization::StateKeySpace;

use crate::damage::damage_type_definition::DamageTypeDefinition;

/// Damage types of a tree's definitions, in their order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DamageTypeDefinitions {
  types: DefinitionTable<DamageTypeId, DamageTypeDefinition>,
  /// Names of `types` by the same ids, for the systems that know no more of a type.
  names: Arc<DamageTypes>,
}

impl Serialize for DamageTypeDefinitions {
  /// Writes each type under its name, in their order.
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    self.types.serialize(serializer)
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
  /// It is a failure for a type to fill an attribute that the game lacks, or that creatures hold no amount of, and to
  /// derive from a type that derives from another.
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
        Ok(id) => (!attributes.get(id).is_some_and(AttributeDefinition::is_stored)).then(|| {
          let filled: &str = filled.as_str();

          format!("is '{filled}', which a hit cannot add to: it adds to 'satiety', 'radiation' or 'alcohol'")
        }),
        Err(message) => Some(message),
      };

      if let Some(problem) = problem {
        loader.push_failure::<DamageTypeDefinition>(name, "fills", problem);
      }
    }

    for (name, damage_type) in &read {
      let Some(base) = damage_type.derives_from.as_ref().map(|base| base.get_name()) else {
        continue;
      };

      if read.get(base).is_some_and(|base| base.derives_from.is_some()) {
        loader.push_failure::<DamageTypeDefinition>(
          name,
          "derives_from",
          format!("is '{base}', which derives from a type itself: name one that does not"),
        );
      }
    }

    let mut types: DefinitionTable<DamageTypeId, DamageTypeDefinition> =
      DefinitionTable::in_order(read, |damage_type| damage_type.order);

    types.read_fingerprints::<DamageTypeDefinition>(loader);

    Self {
      names: Arc::new(DamageTypes::new(types.iter_names().map(String::from))),
      types,
    }
  }

  /// Returns the names of the types with their ids.
  pub fn get_names(&self) -> &Arc<DamageTypes> {
    &self.names
  }

  /// Returns the key space by which a save names damage types.
  pub fn get_key_space(&self) -> &dyn StateKeySpace {
    &self.types
  }

  /// Returns the type `id`, or `None` for the id of another game.
  pub fn get(&self, id: DamageTypeId) -> Option<&DamageTypeDefinition> {
    self.types.get(id)
  }

  /// Returns the rule by which a hit of the type `id` moves the body it strikes. One of another game moves nobody.
  pub(crate) fn get_knockback(&self, id: DamageTypeId) -> KnockbackRule {
    self.get(id).map_or(KnockbackRule::NONE, |definition| KnockbackRule {
      push: definition.push,
      stops_player: definition.stops_player,
    })
  }

  /// Returns the types as health takes their hits, with the attributes of `attributes`, the registry they were read
  /// with.
  pub fn get_rules(&self, attributes: &AttributeRegistry) -> DamageRules {
    let list_attributes = |start: &str, name: &str, base: Option<&str>| -> Vec<AttributeId> {
      std::iter::once(name)
        .chain(base)
        .filter_map(|name| attributes.find(&format!("{start}{name}")))
        .collect()
    };

    DamageRules::new(
      self
        .types
        .iter()
        .zip(self.types.iter_names())
        .map(|((id, definition), name)| {
          let DamageTypeDefinition {
            order: _,
            derives_from,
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
          let base: Option<&str> = derives_from.as_ref().map(|base| base.get_name());

          DamageRule {
            id,
            name: String::from(name),
            derives_from: base.map(String::from),
            armor: *armor,
            armor_share: *armor_share,
            takes_health: *takes_health,
            takes_stamina: *takes_stamina,
            fills: fills.as_ref().and_then(|filled| attributes.find(filled.as_str())),
            is_bone_scaled: *is_bone_scaled,
            opens_wound: *opens_wound,
            immunities: list_attributes(Self::IMMUNITY, name, base),
            protections: list_attributes(Self::PROTECTION, name, base),
          }
        }),
    )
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
