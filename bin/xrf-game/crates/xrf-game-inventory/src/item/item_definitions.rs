use serde::Serialize;
use xray_spawn::{AlifeClass, ClsId};
use xrf_collections::{BTreeMap, HashMap};
use xrf_game_config::{ConfigFile, ConfigIssue, SectionDefinitionCheck, SectionNames};
use xrf_game_definition::DefinitionLoader;

use crate::item::item_definition::ItemDefinition;

/// Items of a game by section, read once with its definitions. Spawns, supplies and the ammo of a weapon name items by
/// section.
#[derive(Clone, Debug, Default, Serialize)]
pub struct ItemDefinitions {
  items: HashMap<String, ItemDefinition>,
  /// Ammo sections of each weapon. A new weapon takes the first.
  ammo_classes: HashMap<String, Vec<String>>,
}

impl ItemDefinitions {
  /// Creates a table of `items` by section, without ammo for any weapon.
  pub fn new(items: impl IntoIterator<Item = (String, ItemDefinition)>) -> Self {
    Self {
      items: items.into_iter().collect(),
      ammo_classes: HashMap::new(),
    }
  }

  /// Sets the ammo sections of the weapon of `section`.
  pub fn with_ammo_classes(mut self, section: &str, ammo_classes: Vec<String>) -> Self {
    self.ammo_classes.insert(String::from(section), ammo_classes);
    self
  }

  /// Reads every item of `loader`, without ammo for any weapon. `sections` gives the sections of the items.
  ///
  /// Reports a failure for an ammo box without a size, and for a size on anything else.
  pub fn read(loader: &mut DefinitionLoader, sections: &SectionNames) -> Self {
    let definitions: BTreeMap<String, ItemDefinition> = loader.read::<ItemDefinition>();

    for (name, definition) in &definitions {
      let is_ammo: bool = definition.class.get_alife_class() == AlifeClass::CseAlifeItemAmmo;
      let class: &str = definition.class.get().get_class_name();

      match definition.box_size {
        None if is_ammo => {
          loader.push_failure::<ItemDefinition>(name, "box_size", format!("is missing, and {class} is ammo"));
        }
        Some(_) if !is_ammo => {
          loader.push_failure::<ItemDefinition>(name, "box_size", format!("is for ammo alone, and {class} is none"));
        }
        _ => {}
      }
    }

    Self::new(sections.key_by_section(definitions))
  }

  /// Returns a warning if `system` holds item sections that nothing defines, or `None` where all are defined. The game
  /// makes no items of such sections.
  pub fn check_sections(&self, system: &ConfigFile) -> Option<ConfigIssue> {
    SectionDefinitionCheck {
      kind: "item",
      effect: "a game makes nothing of them",
    }
    .run(
      system,
      |class| ClsId::from_class_name(class).is_some_and(|class| AlifeClass::from_cls_id(&class).is_inventory_item()),
      |section| self.items.contains_key(section),
    )
  }

  /// Returns the item of `section`, or `None` for a section that makes no inventory item.
  pub fn get(&self, section: &str) -> Option<&ItemDefinition> {
    self.items.get(section)
  }

  /// Returns the class of the items made from `section`.
  pub fn get_class(&self, section: &str) -> Option<&ClsId> {
    self.get(section).map(|item| item.class.get())
  }

  /// Returns the ammo sections of a weapon of `section`. The list is empty for anything else.
  pub fn get_ammo_classes(&self, section: &str) -> &[String] {
    self.ammo_classes.get(section).map_or(&[], Vec::as_slice)
  }

  /// Returns every item with its section, in no particular order.
  pub fn iter(&self) -> impl Iterator<Item = (&str, &ItemDefinition)> {
    self.items.iter().map(|(section, item)| (section.as_str(), item))
  }

  /// Returns every sound the items' uses make. A sound named several times is repeated.
  pub fn list_sounds(&self) -> impl Iterator<Item = &str> {
    self
      .items
      .values()
      .filter_map(|item| item.usage.as_ref()?.sound.as_deref())
  }

  pub fn len(&self) -> usize {
    self.items.len()
  }

  pub fn is_empty(&self) -> bool {
    self.items.is_empty()
  }
}
