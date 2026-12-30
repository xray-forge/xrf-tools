use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_game_contract::{BoneGroupCheck, EntityReferences};
use xrf_game_definition::DefinitionLoader;
use xrf_game_objects::EntityName;

use crate::damage::damage_rules::DamageRules;
use crate::definition::armor_definition::ArmorDefinition;
use crate::definition::armor_kind::ArmorKind;
use crate::definition::armor_rule::ArmorRule;

/// Outfits and helmets of a game by entity, read once with its definitions.
#[derive(Clone, Debug, Default, Serialize)]
#[serde(transparent)]
pub struct ArmorDefinitions {
  armors: BTreeMap<EntityName, ArmorDefinition>,
}

impl ArmorDefinitions {
  /// Reads every armour of `loader`. `references` are those of the entities.
  ///
  /// Reports a failure for a plate over no bone, for a bone under two plates, and for a protection or a wear that the
  /// type's rule of `rules` never reads.
  pub fn read(loader: &mut DefinitionLoader, references: &EntityReferences<ArmorKind>, rules: &DamageRules) -> Self {
    let armors: BTreeMap<String, ArmorDefinition> = loader.read::<ArmorDefinition>();

    for (name, armor) in &armors {
      BoneGroupCheck {
        name,
        path: "bullets.plates",
      }
      .run::<ArmorDefinition>(loader, armor.bullets.plates.iter().map(|plate| plate.bones.as_slice()));

      for (path, message) in Self::list_unread(armor, rules) {
        loader.push_failure::<ArmorDefinition>(name, &path, message);
      }
    }

    references.check_used(loader, &armors);

    Self {
      armors: references.key_by_entity(&armors),
    }
  }

  /// Returns the path of each value of `armor` that no hit reads, with the reason.
  fn list_unread(armor: &ArmorDefinition, rules: &DamageRules) -> Vec<(String, &'static str)> {
    let mut unread: Vec<(String, &'static str)> = Vec::new();

    for (name, _) in armor.protection.iter() {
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
      if rules.find(name).is_some_and(|rule| rule.armor == ArmorRule::None) {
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

  /// Returns the entity of every armour.
  pub fn list_entities(&self) -> impl Iterator<Item = &EntityName> {
    self.armors.keys()
  }
}
