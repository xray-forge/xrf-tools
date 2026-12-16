use xrf_collections::HashMap;
use xrf_game_config::{ConfigFile, ConfigIssues, ConfigReader};
use xrf_spawn::{AlifeClass, ClsId};

use crate::item::item_config::ItemConfig;
use crate::item::item_usage::ItemUsage;

/// Every inventory item section of a tree's configs by name, read once at a new game: each section whose `class` makes
/// an inventory item.
#[derive(Clone, Debug, Default)]
pub struct ItemConfigs {
  /// Each item section's class and config.
  items: HashMap<String, (ClsId, ItemConfig)>,
}

impl ItemConfigs {
  /// A table of `items` by section with their classes.
  pub fn new(items: impl IntoIterator<Item = (String, ClsId, ItemConfig)>) -> Self {
    Self {
      items: items
        .into_iter()
        .map(|(section, class, config)| (section, (class, config)))
        .collect(),
    }
  }

  /// Reads every section of `system` whose `class` is an inventory item's. A class the game does not know is skipped
  /// silently, as only items matter here. Missing keys keep their defaults and are logged at debug level under one
  /// count: X-Ray reads an item's keys only when one is made, so template sections such as `[ammo_base]`, never made,
  /// may lack them.
  pub fn read(system: &ConfigFile) -> Self {
    let mut items: HashMap<String, (ClsId, ItemConfig)> = HashMap::new();
    let mut issues: ConfigIssues = ConfigIssues::default();

    for name in system.get_section_names() {
      let Some(mut section): Option<ConfigReader<'_, '_>> = system.read_section(name, &mut issues) else {
        continue;
      };
      let Some(class): Option<ClsId> = section
        .get_text("class")
        .and_then(|class| ClsId::from_class_name(class.trim()))
        .filter(|class| AlifeClass::from_cls_id(class).is_inventory_item())
      else {
        continue;
      };
      let mut config: ItemConfig = ItemConfig::read(&mut section, AlifeClass::from_cls_id(&class));

      // `II_FOOD`, `II_MEDKI` and the other eatables are all `S_FOOD` here, as `CEatableItem` serves them all.
      if class == ClsId::SFood {
        config.usage = Some(ItemUsage::read(&mut section));
      }

      items.insert(String::from(name), (class, config));
    }

    log::info!(
      "Inventory: {} item sections, {} keys an item made of one would miss, listed at debug level",
      items.len(),
      issues.len()
    );

    for issue in &issues {
      log::debug!("Item config: {issue}");
    }

    Self { items }
  }

  /// The item of `section`; `None` for a section that makes no inventory item.
  pub fn get(&self, section: &str) -> Option<&ItemConfig> {
    self.items.get(section).map(|(_, config)| config)
  }

  /// The class an item of `section` is made as.
  pub fn get_class(&self, section: &str) -> Option<&ClsId> {
    self.items.get(section).map(|(class, _)| class)
  }

  /// Returns every sound the items' uses make, one several name each time.
  pub fn list_sounds(&self) -> impl Iterator<Item = &str> {
    self
      .items
      .values()
      .filter_map(|(_, config)| config.usage.as_ref()?.sound.as_deref())
  }

  pub fn len(&self) -> usize {
    self.items.len()
  }

  pub fn is_empty(&self) -> bool {
    self.items.is_empty()
  }
}
