use serde::Serialize;
use xray_spawn::{AlifeClass, ClsId};
use xrf_collections::{BTreeMap, HashMap};
use xrf_game_config::{ConfigFile, ConfigIssue, SectionDefinitionCheck, SectionNames};
use xrf_game_contract::{ItemType, ItemTypes};
use xrf_game_definition::{DefinitionChoice, DefinitionLoader};

use crate::item::item_definition::ItemDefinition;

/// Items of a game by section, read once with its definitions. Spawns, supplies and the ammo of a weapon name items by
/// section.
#[derive(Clone, Debug, Default, Serialize)]
pub struct ItemDefinitions {
  items: HashMap<String, ItemDefinition>,
  /// Type of each item, for the systems that ask nothing else of one.
  #[serde(skip)]
  types: ItemTypes,
  /// Ammo sections of each weapon. A new weapon takes the first.
  ammo_classes: HashMap<String, Vec<String>>,
  /// X-Ray's class of each item section of the configs, which the objects made from it record.
  classes: HashMap<String, ClsId>,
}

impl ItemDefinitions {
  /// Creates a table of `items` by section, without ammo for any weapon.
  pub fn new(items: impl IntoIterator<Item = (String, ItemDefinition)>) -> Self {
    let items: HashMap<String, ItemDefinition> = items.into_iter().collect();

    Self {
      types: ItemTypes::new(items.iter().map(|(section, item)| (section.clone(), item.r#type))),
      items,
      ammo_classes: HashMap::new(),
      classes: HashMap::new(),
    }
  }

  /// Sets the class of each item section of `system`, a tree's resolved `system.ltx`.
  pub fn with_classes(mut self, system: &ConfigFile) -> Self {
    self.classes = system
      .get_ltx()
      .iter()
      .filter_map(|(name, section)| {
        Some((
          String::from(name),
          ClsId::from_class_name(section.get("class")?.trim())?,
        ))
      })
      .filter(|(_, class)| AlifeClass::from_cls_id(class).is_inventory_item())
      .collect();
    self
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
      let is_ammo: bool = definition.r#type == ItemType::Ammo;

      match definition.box_size {
        None if is_ammo => {
          loader.push_failure::<ItemDefinition>(name, "box_size", String::from("is missing, and the item is ammo"));
        }
        Some(_) if !is_ammo => {
          loader.push_failure::<ItemDefinition>(
            name,
            "box_size",
            format!(
              "is for ammo alone, and the item is a '{}'",
              definition.r#type.get_name()
            ),
          );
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

  /// Returns the class that objects made from item `section` record: that of its config section, else the usual one of
  /// its type.
  pub fn get_class(&self, section: &str) -> Option<ClsId> {
    let item: &ItemDefinition = self.get(section)?;

    Some(
      self
        .classes
        .get(section)
        .cloned()
        .unwrap_or_else(|| Self::get_usual_class(item.r#type)),
    )
  }

  /// Returns the type of every item, for the systems that ask nothing else of one.
  pub const fn get_types(&self) -> &ItemTypes {
    &self.types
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

  /// Returns the class of items of `type` that have no config section.
  const fn get_usual_class(r#type: ItemType) -> ClsId {
    match r#type {
      ItemType::Firearm => ClsId::WpAk74,
      ItemType::Launcher => ClsId::WpRG6,
      ItemType::Knife => ClsId::WpKnife,
      ItemType::Binoculars => ClsId::WpBinoc,
      ItemType::Grenade => ClsId::GF1S,
      ItemType::Ammo => ClsId::AmmoS,
      ItemType::WeaponAddon => ClsId::WpScope,
      ItemType::Outfit => ClsId::EStlk,
      ItemType::Helmet => ClsId::EHlmet,
      ItemType::Artefact => ClsId::Artefact,
      ItemType::Detector => ClsId::DetSimp,
      ItemType::Bolt => ClsId::IIBolt,
      ItemType::Consumable => ClsId::SFood,
      ItemType::Miscellaneous => ClsId::IIAttch,
    }
  }
}
