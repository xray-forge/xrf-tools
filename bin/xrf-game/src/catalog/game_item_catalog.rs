use std::time::Instant;

use xrf_collections::HashMap;
use xrf_game_config::{ConfigFile, ConfigIssues, ConfigReader, ConfigSource};
use xrf_game_inventory::ItemConfig;
use xrf_spawn::{AlifeClass, ClsId};
use xrf_translation::TranslationTable;
use xrf_vfs::XraySearch;

use crate::catalog::game_catalog_item::GameCatalogItem;
use crate::catalog::game_item_category::GameItemCategory;
use crate::catalog::game_item_picture::GameItemPicture;
use crate::host::game_configs::GameConfigs;

/// Every item section a tree can make, as the developer tools and the player's screens show them: by category, then
/// name, each with its name and description in the tree's language and its picture's cells on the sheet. Read once per
/// tree, as its host is built; presentation alone, never read by the loop. It holds no pixels: `GameItemIcons` decodes
/// pictures as screens show them.
#[derive(Debug, Default)]
pub(crate) struct GameItemCatalog {
  /// In listing order: by category, then name, then section.
  items: Vec<GameCatalogItem>,
  /// Each item's index in `items`, by section.
  sections: HashMap<String, usize>,
}

impl GameItemCatalog {
  /// Section and key naming the language the tree's string tables are read in (`localization.ltx`).
  const LANGUAGE_SECTION: &'static str = "string_table";
  const LANGUAGE_KEY: &'static str = "language";

  /// The language read where the tree names none.
  const DEFAULT_LANGUAGE: &'static str = "eng";

  /// The key marking a section the SDK's spawn list offers; a template such as `[af_base]` lacks it.
  const SPAWN_KEY: &'static str = "$spawn";

  /// The directory holding a language's string tables, its name appended.
  const TEXT_DIRECTORY: &'static str = "configs\\text\\";

  /// Reads the catalog of `configs` over `search`: every section the spawn list offers (`$spawn`) whose `class` makes
  /// an inventory item and that spans inventory cells, a weapon's or ammo's variant naming another `parent_section` left out and a quest item listed
  /// apart, as OpenXRay's spawner sorts them (`CObjectFactory::init_spawn_data`). A string table that does not read is
  /// logged and leaves names untranslated.
  pub(crate) fn read(configs: &GameConfigs, search: &XraySearch) -> Self {
    let started: Instant = Instant::now();
    let system: &ConfigFile = configs.get_system();
    let language: String = Self::read_language(system);
    let strings: TranslationTable =
      TranslationTable::read_in(search, &format!("{}{language}", Self::TEXT_DIRECTORY), &language).unwrap_or_else(
        |error| {
          log::warn!("The '{language}' string tables do not read, so items show their sections: {error}");

          TranslationTable::default()
        },
      );
    let catalog: Self = Self::of_system(system, &strings);

    log::info!(
      "Item catalog: {} items, {} '{language}' strings, read in {:.1?}",
      catalog.items.len(),
      strings.len(),
      started.elapsed()
    );

    catalog
  }

  /// The catalog of `system`'s item sections, their texts looked up in `strings`.
  pub(crate) fn of_system(system: &ConfigFile, strings: &TranslationTable) -> Self {
    let mut issues: ConfigIssues = ConfigIssues::default();
    let mut items: Vec<GameCatalogItem> = system
      .get_section_names()
      .filter_map(|name| Self::read_item(system.read_section(name, &mut issues)?, strings))
      .collect();

    items.sort_by(|left, right| {
      (left.category, left.name.to_lowercase(), &left.section).cmp(&(
        right.category,
        right.name.to_lowercase(),
        &right.section,
      ))
    });

    Self::of(items)
  }

  /// A catalog of `items`, already in listing order.
  pub(crate) fn of(items: Vec<GameCatalogItem>) -> Self {
    let sections: HashMap<String, usize> = items
      .iter()
      .enumerate()
      .map(|(index, item)| (item.section.clone(), index))
      .collect();

    Self { items, sections }
  }

  /// Every item, in listing order.
  pub(crate) fn get_items(&self) -> &[GameCatalogItem] {
    &self.items
  }

  /// The item of `section`; `None` for a section the catalog does not list.
  pub(crate) fn get(&self, section: &str) -> Option<&GameCatalogItem> {
    self.sections.get(section).and_then(|index| self.items.get(*index))
  }

  /// The language the tree's string tables are read in: its `[string_table]`'s `language`, else English.
  fn read_language(system: &ConfigFile) -> String {
    let mut issues: ConfigIssues = ConfigIssues::default();

    system
      .read_section(Self::LANGUAGE_SECTION, &mut issues)
      .and_then(|section| section.get_text(Self::LANGUAGE_KEY))
      .map(str::trim)
      .filter(|language| !language.is_empty())
      .unwrap_or(Self::DEFAULT_LANGUAGE)
      .to_owned()
  }

  /// The item `section` lists, its texts looked up in `strings` (an untranslated name shows the section, an
  /// untranslated description none, never a string's ID) and its weight, cost and quest flag as the inventory
  /// reads them (`ItemConfig::read`), so the lists never show a value play reads apart; `None` for one making no
  /// inventory item, spanning no cell, or a weapon's variant.
  fn read_item(mut section: ConfigReader<'_, '_>, strings: &TranslationTable) -> Option<GameCatalogItem> {
    let class: &str = section.get_text("class")?.trim();
    let kind: AlifeClass = AlifeClass::from_cls_id(&ClsId::from_class_name(class)?);

    if !kind.is_inventory_item() {
      return None;
    }

    section.get_text(Self::SPAWN_KEY)?;

    let name: &str = section.get_name();
    let picture: GameItemPicture = GameItemPicture::read(&mut section)?;
    let config: ItemConfig = ItemConfig::read(&mut section, kind);
    let category: GameItemCategory = if config.is_quest {
      GameItemCategory::Quest
    } else {
      GameItemCategory::detect(section.get_text("kind"), section.get_text("weapon_class"), class)
    };

    if category.is_weapon()
      && section
        .get_text("parent_section")
        .is_some_and(|parent| parent.trim() != name)
    {
      return None;
    }

    Some(GameCatalogItem {
      section: name.to_owned(),
      category,
      class: class.to_owned(),
      name: section
        .get_text("inv_name")
        .and_then(|id| strings.get(id.trim()))
        .and_then(|text| GameCatalogItem::split_text(text).into_iter().next())
        .unwrap_or_else(|| name.to_owned()),
      description: section
        .get_text("description")
        .and_then(|id| strings.get(id.trim()))
        .map(GameCatalogItem::split_text)
        .unwrap_or_default(),
      weight: config.weight,
      cost: config.cost,
      picture,
    })
  }
}
