use std::sync::Arc;

use xrf_game_attributes::AttributeRegistry;
use xrf_game_config::{ConfigFile, SectionNames};
use xrf_game_definition::{DefinitionKindSchema, DefinitionLoader};
use xrf_game_effects::EffectDefinitions;
use xrf_game_facts::FactDefinitions;
use xrf_game_health::{ArmorDefinition, ArmorDefinitions};
use xrf_game_inventory::{ItemDefinition, ItemDefinitions};
use xrf_game_script::RuleDefinitions;
use xrf_game_weapons::{WeaponDefinition, WeaponDefinitions, WeaponKind};
use xrf_spawn::ClsId;

use crate::spawn::game_creatures::GameCreatures;

/// Definitions of a tree, one field per kind.
#[derive(Clone, Debug, Default)]
pub struct GameDefinitions {
  pub effects: EffectDefinitions,
  /// Shared between every started game and the screens that list items.
  pub items: Arc<ItemDefinitions>,
  pub weapons: Arc<WeaponDefinitions>,
  pub armors: Arc<ArmorDefinitions>,
  pub creatures: GameCreatures,
  pub facts: Arc<FactDefinitions>,
  pub rules: Arc<RuleDefinitions>,
}

impl GameDefinitions {
  /// Reads every kind the game knows from `loader`, which keeps the issues.
  ///
  /// `system` is the tree's resolved `system.ltx`, which names the sections objects are made from; `None` when it does
  /// not resolve.
  pub fn read(loader: &mut DefinitionLoader, system: Option<&ConfigFile>) -> Self {
    let sections: SectionNames = SectionNames::of_system(system);
    let weapons: WeaponDefinitions = WeaponDefinitions::read(loader, &sections);
    let items: ItemDefinitions = weapons
      .get_weapons()
      .iter()
      .fold(ItemDefinitions::read(loader, &sections), |items, (section, weapon)| {
        items.with_ammo_classes(section, weapon.ammo_classes.clone())
      });

    let armors: ArmorDefinitions = ArmorDefinitions::read(loader, &sections);
    let effects: EffectDefinitions = EffectDefinitions::read(loader, &AttributeRegistry::default());
    let creatures: GameCreatures = GameCreatures::read(loader, &sections);
    // Read after those, as a fact may name a definition of any of them.
    let facts: FactDefinitions = FactDefinitions::read(loader);
    // Read last, as a rule names facts and what they may name.
    let rules: RuleDefinitions = RuleDefinitions::read(loader, &facts);

    Self::check_weapons(loader, &items, &weapons);
    Self::check_armors(loader, &items, &armors);

    Self {
      effects,
      items: Arc::new(items),
      weapons: Arc::new(weapons),
      armors: Arc::new(armors),
      creatures,
      facts: Arc::new(facts),
      rules: Arc::new(rules),
    }
  }

  /// Lists every kind [`Self::read`] reads, by name, with its fields.
  pub fn list_kinds() -> Vec<DefinitionKindSchema> {
    let mut loader: DefinitionLoader = DefinitionLoader::new(&[]);

    Self::read(&mut loader, None);
    loader.list_kinds()
  }

  /// Warns of a firearm without a weapon definition, and of a weapon definition without an item.
  fn check_weapons(loader: &mut DefinitionLoader, items: &ItemDefinitions, weapons: &WeaponDefinitions) {
    for (section, item) in items.iter() {
      if WeaponKind::from_cls_id(item.class.get()).is_some() && weapons.get(section).is_none() {
        loader.push_warning::<ItemDefinition>(
          &SectionNames::get_name(section),
          "is a firearm with no weapon definition, so it does not fire",
        );
      }
    }

    for section in weapons.get_weapons().keys() {
      if items.get(section).is_none() {
        loader.push_warning::<WeaponDefinition>(
          &SectionNames::get_name(section),
          "is no item's, so nothing in the game fires by it",
        );
      }
    }
  }

  /// Warns of an outfit or helmet without an armor definition, and of an armor definition without one.
  fn check_armors(loader: &mut DefinitionLoader, items: &ItemDefinitions, armors: &ArmorDefinitions) {
    let is_worn = |item: &ItemDefinition| matches!(item.class.get(), ClsId::EStlk | ClsId::EHlmet);

    for (section, item) in items.iter() {
      if is_worn(item) && armors.get(section).is_none() {
        loader.push_warning::<ItemDefinition>(
          &SectionNames::get_name(section),
          "is an outfit or helmet with no armor definition, so it protects from nothing",
        );
      }
    }

    for section in armors.list_sections() {
      if !items.get(section).is_some_and(is_worn) {
        loader.push_warning::<ArmorDefinition>(
          &SectionNames::get_name(section),
          "is no outfit's or helmet's, so nothing in the game is protected by it",
        );
      }
    }
  }
}
