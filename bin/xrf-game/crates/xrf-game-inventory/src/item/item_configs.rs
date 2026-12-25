use std::borrow::Cow;

use xrf_collections::{BTreeMap, BTreeSet, HashMap};
use xrf_game_config::{ConfigFile, ConfigIssue, ConfigIssues, ConfigReader, Severity};
use xrf_game_definition::DefinitionLoader;
use xrf_spawn::{AlifeClass, ClsId};
use xrf_text::EditDistance;

use crate::item::item_config::ItemConfig;
use crate::item::item_definition::ItemDefinition;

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
  /// may lack them. How an item is used comes from the definition of its name in `definitions`.
  pub fn read(system: &ConfigFile, definitions: &BTreeMap<String, ItemDefinition>) -> Self {
    let mut items: HashMap<String, (ClsId, ItemConfig)> = HashMap::new();
    let mut issues: ConfigIssues = ConfigIssues::default();

    for name in system.get_section_names() {
      let Some(mut section): Option<ConfigReader<'_, '_>> = system.read_section(name, &mut issues) else {
        continue;
      };
      let Some(class): Option<ClsId> = Self::read_class(&mut section) else {
        continue;
      };
      let mut config: ItemConfig = ItemConfig::read(&mut section, AlifeClass::from_cls_id(&class));

      config.usage = definitions
        .get(Self::get_definition_name(name).as_ref())
        .and_then(|definition| definition.usage.clone());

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

  /// Returns the warning that these items, read from `system`, hold food and medicine while no definition says how any
  /// item is used, as in a tree whose definitions were never written; `None` where some item is for using.
  pub fn check_usages(&self, system: &ConfigFile) -> Option<ConfigIssue> {
    let eatables: usize = self.items.values().filter(|(class, _)| *class == ClsId::SFood).count();

    (eatables > 0 && self.items.values().all(|(_, config)| config.usage.is_none())).then(|| ConfigIssue {
      file: String::from(system.get_path()),
      section: None,
      key: None,
      message: format!("none of its {eatables} food and medicine sections can be used, as no definition says how"),
      severity: Severity::Warning,
    })
  }

  /// Warns `loader`, which read `definitions`, of each that no section of `system` makes an item of: nothing in the
  /// game is what it defines, most often as its name is misspelt.
  pub fn check_definitions(
    system: &ConfigFile,
    definitions: &BTreeMap<String, ItemDefinition>,
    loader: &mut DefinitionLoader,
  ) {
    let mut issues: ConfigIssues = ConfigIssues::default();
    let made: BTreeSet<Cow<'_, str>> = system
      .get_section_names()
      .filter(|name| {
        system
          .read_section(name, &mut issues)
          .and_then(|mut section| Self::read_class(&mut section))
          .is_some()
      })
      .map(Self::get_definition_name)
      .collect();

    for name in definitions.keys().filter(|name| !made.contains(name.as_str())) {
      let advice: String = EditDistance::find_closest(name, made.iter().map(AsRef::as_ref))
        .map(|closest| format!("; did you mean '{closest}'?"))
        .unwrap_or_default();

      loader.push_warning::<ItemDefinition>(name, format!("no config section makes an item of this name{advice}"));
    }
  }

  /// Returns the class `section` makes an inventory item of; `None` for any other section.
  fn read_class(section: &mut ConfigReader<'_, '_>) -> Option<ClsId> {
    section
      .get_text("class")
      .and_then(|class| ClsId::from_class_name(class.trim()))
      .filter(|class| AlifeClass::from_cls_id(class).is_inventory_item())
  }

  /// Returns the name `section`'s item is defined by: its own, where a dot, which no definition's name holds, stands as
  /// an underscore.
  fn get_definition_name(section: &str) -> Cow<'_, str> {
    if section.contains('.') {
      Cow::Owned(section.replace('.', "_"))
    } else {
      Cow::Borrowed(section)
    }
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
