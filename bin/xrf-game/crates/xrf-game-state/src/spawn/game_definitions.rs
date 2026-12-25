use std::sync::Arc;

use xrf_game_attributes::AttributeRegistry;
use xrf_game_config::{ConfigFile, SectionNames};
use xrf_game_definition::DefinitionLoader;
use xrf_game_effects::EffectDefinitions;
use xrf_game_inventory::{ItemDefinition, ItemDefinitions};
use xrf_game_weapons::{WeaponDefinition, WeaponDefinitions, WeaponKind};

/// Everything a tree's definition files say, each kind by the type its system declares.
#[derive(Clone, Debug, Default)]
pub struct GameDefinitions {
  pub effects: EffectDefinitions,
  /// Shared, as every game started and the screens listing items read one table.
  pub items: Arc<ItemDefinitions>,
  pub weapons: Arc<WeaponDefinitions>,
}

impl GameDefinitions {
  /// Reads every kind the game knows from `loader`, which keeps the issues: a new kind is one more field. `system`,
  /// the tree's resolved `system.ltx`, says the sections objects are made by; `None` where it does not resolve.
  pub fn read(loader: &mut DefinitionLoader, system: Option<&ConfigFile>) -> Self {
    let sections: SectionNames = SectionNames::of_system(system);
    let weapons: WeaponDefinitions = WeaponDefinitions::read(loader, &sections);
    let items: ItemDefinitions = weapons
      .get_weapons()
      .keys()
      .fold(ItemDefinitions::read(loader, &sections), |items, section| {
        items.with_ammo_classes(section, weapons.get_ammo_classes(section).to_vec())
      });

    Self::check_weapons(loader, &items, &weapons);

    Self {
      effects: EffectDefinitions::read(loader, &AttributeRegistry::default()),
      items: Arc::new(items),
      weapons: Arc::new(weapons),
    }
  }

  /// Warns of a firearm `weapons` does not say the fire of, and of a weapon no item is.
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
}
