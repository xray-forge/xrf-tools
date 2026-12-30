use std::sync::Arc;

use serde::Serialize;
use xrf_collections::{BTreeMap, BTreeSet};
use xrf_game_contract::{BodyZones, BoneGroup, EntityReferences};
use xrf_game_definition::DefinitionLoader;
use xrf_game_objects::EntityName;

use crate::damage::damage_rules::DamageRules;
use crate::definition::armor_definition::ArmorDefinition;
use crate::definition::armor_kind::ArmorKind;
use crate::definition::armor_rule::ArmorRule;
use crate::definition::creature_visual_definition::CreatureVisualDefinition;

/// Armour of a game, read once with its definitions: that of outfits and helmets by entity, and all of it by name.
#[derive(Clone, Debug, Default, Serialize)]
#[serde(transparent)]
pub struct ArmorDefinitions {
  armors: BTreeMap<EntityName, ArmorDefinition>,
  /// Every armour by name, shared with the visuals that name it.
  #[serde(skip)]
  names: BTreeMap<String, Arc<ArmorDefinition>>,
}

impl ArmorDefinitions {
  /// Reads every armour of `loader`, which the entities of `references` and the `visuals` name, with the bones that its
  /// plates have of `zones`.
  ///
  /// Reports a failure for a plate over no bone, for a bone under two plates, and for a protection or a wear that the
  /// type's rule of `rules` never reads.
  pub fn read(
    loader: &mut DefinitionLoader,
    references: &EntityReferences<ArmorKind>,
    visuals: &BTreeMap<String, CreatureVisualDefinition>,
    zones: &BodyZones,
    rules: &DamageRules,
  ) -> Self {
    let mut armors: BTreeMap<String, ArmorDefinition> = loader.read::<ArmorDefinition>();

    for (name, armor) in &mut armors {
      zones.fill::<ArmorDefinition>(
        loader,
        name,
        "bullets.plates",
        armor.bullets.plates.iter_mut().map(|plate| BoneGroup {
          zones: &plate.zones,
          bones: &mut plate.bones,
        }),
      );

      for (path, message) in Self::list_unread(armor, rules) {
        loader.push_failure::<ArmorDefinition>(name, &path, message);
      }
    }

    let of_visuals: BTreeSet<&str> = visuals
      .values()
      .filter_map(|visual| Some(visual.armor.as_ref()?.get_name()))
      .collect();
    let of_items: BTreeMap<String, ArmorDefinition> = armors
      .iter()
      .filter(|(name, _)| !of_visuals.contains(name.as_str()))
      .map(|(name, armor)| (name.clone(), armor.clone()))
      .collect();

    references.check_used(loader, &of_items);

    Self {
      armors: references.key_by_entity(&armors),
      names: armors
        .into_iter()
        .map(|(name, armor)| (name, Arc::new(armor)))
        .collect(),
    }
  }

  /// Returns the path of each value of `armor` that no hit reads, with the reason.
  fn list_unread(armor: &ArmorDefinition, rules: &DamageRules) -> Vec<(String, &'static str)> {
    let mut unread: Vec<(String, &'static str)> = Vec::new();

    for (name, _) in armor.protection.iter() {
      // A type that derives from the named one may read what that one does not.
      if rules
        .list_readers(name, &armor.protection)
        .any(|rule| rule.armor == ArmorRule::Flat)
      {
        continue;
      }

      match rules.find(name).map(|rule| rule.armor) {
        Some(ArmorRule::Plates) => unread.push((
          format!("protection.{name}"),
          "is against a damage type that only plates stop: write its armour under bullets",
        )),
        Some(ArmorRule::None) => unread.push((
          format!("protection.{name}"),
          "is against a damage type that no armour stops",
        )),
        Some(ArmorRule::Flat) | None => {}
      }
    }

    for (name, _) in armor.wear.iter() {
      if rules.find(name).is_some()
        && rules
          .list_readers(name, &armor.wear)
          .all(|rule| rule.armor == ArmorRule::None)
      {
        unread.push((
          format!("wear.{name}"),
          "is by a damage type that passes armour without wearing it",
        ));
      }
    }

    unread
  }

  /// Returns the armour of `entity`, or `None` for an entity that is no outfit or helmet.
  pub fn get(&self, entity: &EntityName) -> Option<&ArmorDefinition> {
    self.armors.get(entity)
  }

  /// Returns the armour `name`, or `None` for a name that nothing declares.
  pub fn find(&self, name: &str) -> Option<&Arc<ArmorDefinition>> {
    self.names.get(name)
  }

  /// Returns the entity of every outfit's and helmet's armour.
  pub fn list_entities(&self) -> impl Iterator<Item = &EntityName> {
    self.armors.keys()
  }
}
