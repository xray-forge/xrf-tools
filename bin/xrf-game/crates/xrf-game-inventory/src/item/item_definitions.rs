use serde::Serialize;
use xrf_collections::{BTreeMap, HashMap};
use xrf_game_config::{ConfigFile, ConfigIssue, ConfigIssues, SectionNames, Severity};
use xrf_game_definition::DefinitionLoader;
use xrf_spawn::{AlifeClass, ClsId};

use crate::item::item_definition::ItemDefinition;

/// Every item a game knows, read once with its definitions, by the section objects made of it name: a spawn, a
/// character's supplies and a weapon's ammo all name items by section.
#[derive(Clone, Debug, Default, Serialize)]
pub struct ItemDefinitions {
  items: HashMap<String, ItemDefinition>,
  /// The ammo sections each weapon fires, its first the one it is made with.
  ammo_classes: HashMap<String, Vec<String>>,
}

impl ItemDefinitions {
  /// A table of `items` by section, none firing anything.
  pub fn new(items: impl IntoIterator<Item = (String, ItemDefinition)>) -> Self {
    Self {
      items: items.into_iter().collect(),
      ammo_classes: HashMap::new(),
    }
  }

  /// Gives the weapon of `section` the ammo sections it fires.
  pub fn with_ammo_classes(mut self, section: &str, ammo_classes: Vec<String>) -> Self {
    self.ammo_classes.insert(String::from(section), ammo_classes);
    self
  }

  /// Reads every item of `loader`, put under the sections `sections` says they are for, none firing anything.
  ///
  /// An ammo box with no size, or a size of anything else, is a failure.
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

  /// Returns the warning that `system` holds item sections nothing defines, as a tree whose definitions were never
  /// written does: a game makes nothing of them. `None` where every one is defined.
  pub fn check_sections(&self, system: &ConfigFile) -> Option<ConfigIssue> {
    let mut issues: ConfigIssues = ConfigIssues::default();
    let sections: Vec<&str> = system
      .get_section_names()
      .filter(|name| {
        system
          .read_section(name, &mut issues)
          .and_then(|section| ClsId::from_class_name(section.get_text("class")?))
          .is_some_and(|class| AlifeClass::from_cls_id(&class).is_inventory_item())
      })
      .collect();
    let undefined: Vec<&str> = sections
      .iter()
      .copied()
      .filter(|section| !self.items.contains_key(*section))
      .collect();

    undefined.first().map(|first| ConfigIssue {
      file: String::from(system.get_path()),
      section: Some(String::from(*first)),
      key: None,
      message: format!(
        "has no item definition, as {} of the {} item sections have none, so a game makes nothing of them",
        undefined.len(),
        sections.len()
      ),
      severity: Severity::Warning,
    })
  }

  /// The item of `section`; `None` for a section that makes no inventory item.
  pub fn get(&self, section: &str) -> Option<&ItemDefinition> {
    self.items.get(section)
  }

  /// The class an item of `section` is made as.
  pub fn get_class(&self, section: &str) -> Option<&ClsId> {
    self.get(section).map(|item| item.class.get())
  }

  /// The ammo sections a weapon of `section` fires; none for anything else.
  pub fn get_ammo_classes(&self, section: &str) -> &[String] {
    self.ammo_classes.get(section).map_or(&[], Vec::as_slice)
  }

  /// Every item with its section, in no order.
  pub fn iter(&self) -> impl Iterator<Item = (&str, &ItemDefinition)> {
    self.items.iter().map(|(section, item)| (section.as_str(), item))
  }

  /// Returns every sound the items' uses make, one several name each time.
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
