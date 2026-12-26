use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_game_attributes::AttributeRegistry;
use xrf_game_config::{ConfigFile, ConfigIssue, SectionDefinitionCheck, SectionNames};
use xrf_game_definition::{DefinitionKindSchema, DefinitionLoader};
use xrf_game_effects::EffectDefinitions;
use xrf_game_health::{ArmorDefinition, ArmorDefinitions, CreatureHealthDefinitions, DefinedCreatures};
use xrf_game_inventory::{ItemDefinition, ItemDefinitions};
use xrf_game_weapons::{WeaponDefinition, WeaponDefinitions, WeaponKind};
use xrf_spawn::{AlifeClass, ClsId};

use crate::spawn::creature_definition::CreatureDefinition;

/// Everything a tree's definition files say, each kind by the type its system declares.
#[derive(Clone, Debug, Default)]
pub struct GameDefinitions {
  pub effects: EffectDefinitions,
  /// Shared, as every game started and the screens listing items read one table.
  pub items: Arc<ItemDefinitions>,
  pub weapons: Arc<WeaponDefinitions>,
  pub armors: Arc<ArmorDefinitions>,
  pub creatures: Arc<DefinedCreatures>,
}

impl GameDefinitions {
  /// Reads every kind the game knows from `loader`, which keeps the issues: a new kind is one more field. `system`,
  /// the tree's resolved `system.ltx`, says the sections objects are made by; `None` where it does not resolve.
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

    Self::check_weapons(loader, &items, &weapons);
    Self::check_armors(loader, &items, &armors);

    Self {
      effects: EffectDefinitions::read(loader, &AttributeRegistry::default()),
      items: Arc::new(items),
      weapons: Arc::new(weapons),
      armors: Arc::new(armors),
      creatures: Arc::new(Self::read_creatures(loader, &sections)),
    }
  }

  /// Reads every creature of `loader` with the definitions it names, put under the sections `sections` says they are
  /// for.
  fn read_creatures(loader: &mut DefinitionLoader, sections: &SectionNames) -> DefinedCreatures {
    let healths: CreatureHealthDefinitions = CreatureHealthDefinitions::read(loader);
    let creatures: BTreeMap<String, CreatureDefinition> = sections.key_by_section(loader.read());

    // A name nothing declares is a failure of the loader's own, so the creature is left out here.
    DefinedCreatures::new(creatures.into_iter().filter_map(|(section, creature)| {
      let immunities: Option<&str> = creature.immunities.as_ref().map(|immunities| immunities.get_name());

      Some((section, healths.find(creature.health.get_name(), immunities)?))
    }))
  }

  /// Returns the warning that `system` holds creature sections nothing defines; `None` where every one is defined.
  /// Crows and phantoms need none, as their sections say nothing a creature is made of.
  pub(crate) fn check_creature_sections(&self, system: &ConfigFile) -> Option<ConfigIssue> {
    SectionDefinitionCheck {
      kind: "creature",
      effect: "nothing harms them",
    }
    .run(
      system,
      |class| {
        ClsId::from_class_name(class)
          .map(|class| AlifeClass::from_cls_id(&class))
          .is_some_and(|class| {
            class.is_creature()
              && !matches!(
                class,
                AlifeClass::CseAlifeCreatureCrow | AlifeClass::CseAlifeCreaturePhantom
              )
          })
      },
      |section| self.creatures.get(section).is_some(),
    )
  }

  /// Lists every kind [`read`](Self::read) reads, by name, with what its definitions hold.
  pub fn list_kinds() -> Vec<DefinitionKindSchema> {
    let mut loader: DefinitionLoader = DefinitionLoader::new(&[]);

    Self::read(&mut loader, None);
    loader.list_kinds()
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

  /// Warns of an outfit or helmet `armors` does not say the protection of, and of armour no outfit or helmet is.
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
