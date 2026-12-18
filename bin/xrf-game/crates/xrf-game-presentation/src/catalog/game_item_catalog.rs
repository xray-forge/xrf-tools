use std::time::Instant;

use xrf_collections::HashMap;
use xrf_game_config::{ConfigFile, ConfigIssues, ConfigReader, ConfigSource};
use xrf_game_inventory::ItemConfig;
use xrf_game_server::GameConfigs;
use xrf_icon_renderer::{IconRenderConfig, ModelShape};
use xrf_item::{Item, ItemIconRender, ItemIconSheet};
use xrf_ltx::Ltx;
use xrf_spawn::{AlifeClass, ClsId};
use xrf_translation::TranslationTable;
use xrf_vfs::{XrayLogicalPath, XraySearch};

use crate::catalog::game_catalog_item::GameCatalogItem;

/// Every item section a tree can make, as the developer tools and the player's screens show them: by category, then
/// name, each with its name and description in the tree's language and where its icon comes from. Read once per tree,
/// as its host is built; presentation alone, never read by the loop. It holds no pixels: `GameItemIcons` decodes
/// pictures as screens show them.
#[derive(Debug, Default)]
pub struct GameItemCatalog {
  /// In listing order: by category, then name, then section.
  items: Vec<GameCatalogItem>,
  /// Each item's index in `items`, by section.
  sections: HashMap<String, usize>,
  /// How the tree's inventory sheet is laid out, which the icons lying on it are cut by.
  sheet: ItemIconSheet,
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
  /// an inventory item and that has an icon, a weapon's or ammo's variant naming another `parent_section` left out. A
  /// string table that does not read is logged and leaves names untranslated, and a sheet's layout that does not is
  /// logged and leaves the sheet read as every X-Ray one is.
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
    let mut catalog: Self = Self::of_system(
      system,
      &strings,
      &|path| search.find(path.as_str()).is_ok_and(|asset| asset.is_some()),
      &|path| ModelShape::find(path, search),
    );

    if let Err(error) = ItemIconRender::require_defaults(system.get_ltx()) {
      log::error!("Icon defaults for what is no category are left unused: {error}");
    }

    catalog.sheet = ItemIconSheet::read(system.get_ltx()).unwrap_or_else(|error| {
      log::error!("The inventory sheet is read with the cells of an X-Ray one: {error}");

      ItemIconSheet::default()
    });

    log::info!(
      "Item catalog: {} items, {} '{language}' strings, read in {:.1?}",
      catalog.items.len(),
      strings.len(),
      started.elapsed()
    );

    catalog
  }

  /// The catalog of `system`'s item sections, their texts looked up in `strings`, `has_file` saying which files the
  /// tree holds and `find_shape` the shape of a model of it.
  pub(crate) fn of_system(
    system: &ConfigFile,
    strings: &TranslationTable,
    has_file: &dyn Fn(&XrayLogicalPath) -> bool,
    find_shape: &dyn Fn(&XrayLogicalPath) -> ModelShape,
  ) -> Self {
    let mut issues: ConfigIssues = ConfigIssues::default();
    let mut items: Vec<GameCatalogItem> = system
      .get_section_names()
      .filter_map(|name| {
        Self::read_item(
          system.read_section(name, &mut issues)?,
          system.get_ltx(),
          strings,
          has_file,
          find_shape,
        )
      })
      .collect();

    items.sort_by(|left, right| {
      (left.item.category, left.name.to_lowercase(), &left.item.section).cmp(&(
        right.item.category,
        right.name.to_lowercase(),
        &right.item.section,
      ))
    });

    Self::of(items)
  }

  /// A catalog of `items`, already in listing order.
  pub fn of(items: Vec<GameCatalogItem>) -> Self {
    let sections: HashMap<String, usize> = items
      .iter()
      .enumerate()
      .map(|(index, item)| (item.item.section.clone(), index))
      .collect();

    Self {
      items,
      sections,
      sheet: ItemIconSheet::default(),
    }
  }

  /// How the tree's inventory sheet is laid out.
  pub(crate) fn get_sheet(&self) -> ItemIconSheet {
    self.sheet
  }

  /// Every item, in listing order.
  pub fn get_items(&self) -> &[GameCatalogItem] {
    &self.items
  }

  /// The item of `section`; `None` for a section the catalog does not list.
  pub(crate) fn get(&self, section: &str) -> Option<&GameCatalogItem> {
    self.sections.get(section).and_then(|index| self.items.get(*index))
  }

  /// How the configs `ltx` draw `item`'s icon from a model, `None` where they keep it from that; a section it cannot be
  /// drawn by is logged and leaves it drawn as its category is, by the configs where they can.
  fn read_render(
    ltx: &Ltx,
    item: &Item,
    find_shape: &dyn Fn(&XrayLogicalPath) -> ModelShape,
  ) -> Option<IconRenderConfig> {
    IconRenderConfig::read_item(ltx, item, find_shape).unwrap_or_else(|error| {
      log::error!("An item's icon is drawn as its category's are: {error}");

      Some(
        IconRenderConfig::of_configs(ltx, item, find_shape)
          .unwrap_or_else(|_| IconRenderConfig::of_item(item, find_shape)),
      )
    })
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

  /// The item `section` of `ltx` lists, its texts looked up in `strings` (an untranslated name shows the section, an
  /// untranslated description none, never a string's ID) and its weight and cost as the inventory reads them
  /// (`ItemConfig::read`), so the lists never show a value play reads apart, the rest as `Item::read` does; `None` for
  /// one making no inventory item, having no icon, or a weapon's variant.
  fn read_item(
    mut section: ConfigReader<'_, '_>,
    ltx: &Ltx,
    strings: &TranslationTable,
    has_file: &dyn Fn(&XrayLogicalPath) -> bool,
    find_shape: &dyn Fn(&XrayLogicalPath) -> ModelShape,
  ) -> Option<GameCatalogItem> {
    let class: &str = section.get_text("class")?.trim();
    let kind: AlifeClass = AlifeClass::from_cls_id(&ClsId::from_class_name(class)?);

    if !kind.is_inventory_item() {
      return None;
    }

    section.get_text(Self::SPAWN_KEY)?;

    let name: &str = section.get_name();
    let item: Item = Item::read(ltx, name, has_file)?;
    let config: ItemConfig = ItemConfig::read(&mut section, kind);

    if item.category.is_weapon()
      && section
        .get_text("parent_section")
        .is_some_and(|parent| parent.trim() != name)
    {
      return None;
    }

    Some(GameCatalogItem {
      render: Self::read_render(ltx, &item, find_shape),
      item,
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
    })
  }
}
