use std::time::Instant;

use xrf_collections::HashMap;
use xrf_game_config::{ConfigFile, ConfigIssues, ConfigSource};
use xrf_game_inventory::{ItemDefinition, ItemPicture, ItemPicturePlace};
use xrf_game_server::GameConfigs;
use xrf_game_state::GameDefinitions;
use xrf_icon_renderer::{IconRenderConfig, ModelShape};
use xrf_item::{Item, ItemCells, ItemIcon, ItemIconDeclaration, ItemIconRender, ItemIconSheet, ItemIconSource};
use xrf_ltx::Ltx;
use xrf_math::Rect;
use xrf_translation::TranslationTable;
use xrf_vfs::{XrayLogicalPath, XraySearch};

use crate::catalog::game_catalog_item::GameCatalogItem;
use crate::catalog::game_item_category::GameItemCategory;

/// Every item a tree lists, as the developer tools and the player's screens show them: by category, then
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

  /// The directory holding a language's string tables, its name appended.
  const TEXT_DIRECTORY: &'static str = "configs\\text\\";

  /// Reads the catalog of the items of `definitions` over `search`, their looks from the sections of `configs`: every
  /// one listed that has a picture. A string table that does not read is logged and leaves names untranslated, and a
  /// sheet's layout that does not is logged and leaves the sheet read as every X-Ray one is.
  pub(crate) fn read(configs: &GameConfigs, definitions: &GameDefinitions, search: &XraySearch) -> Self {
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
    let mut catalog: Self = Self::of_definitions(
      definitions,
      system.get_ltx(),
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

  /// The catalog of the items of `definitions`, their looks read from `ltx` and their texts looked up in `strings`,
  /// `has_file` saying which files the tree holds and `find_shape` the shape of a model of it.
  pub(crate) fn of_definitions(
    definitions: &GameDefinitions,
    ltx: &Ltx,
    strings: &TranslationTable,
    has_file: &dyn Fn(&XrayLogicalPath) -> bool,
    find_shape: &dyn Fn(&XrayLogicalPath) -> ModelShape,
  ) -> Self {
    let mut items: Vec<GameCatalogItem> = definitions
      .items
      .iter()
      .filter(|(_, definition)| definition.is_listed)
      .filter_map(|(section, definition)| {
        let item: Item = Item {
          addons: definitions.weapons.get(section).map(|weapon| weapon.addons.clone()),
          ..Self::read_item(section, definition, ltx, has_file)?
        };

        Some(GameCatalogItem {
          render: Self::read_render(ltx, &item, find_shape),
          item,
          class: definition.class.get().get_class_name().to_owned(),
          name: definition
            .name
            .as_deref()
            .and_then(|id| strings.get(id))
            .and_then(|text| GameCatalogItem::split_text(text).into_iter().next())
            .unwrap_or_else(|| section.to_owned()),
          description: definition
            .description
            .as_deref()
            .and_then(|id| strings.get(id))
            .map(GameCatalogItem::split_text)
            .unwrap_or_default(),
          weight: definition.weight,
          cost: definition.cost,
        })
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

  /// What `definition` says of the item of `section` to whoever shows it, its light as its section of `ltx` says it
  /// and no addons, which a weapon's definition says; `None` for one with no picture.
  fn read_item(
    section: &str,
    definition: &ItemDefinition,
    ltx: &Ltx,
    has_file: &dyn Fn(&XrayLogicalPath) -> bool,
  ) -> Option<Item> {
    let picture: &ItemPicture = definition.picture.as_ref()?;
    let cells: ItemCells = ItemCells {
      columns: picture.columns,
      rows: picture.rows,
    };
    let icon_render: ItemIconRender = match &picture.model_look {
      _ if !picture.is_model_drawn => ItemIconRender::Never,
      Some(look) => ItemIconRender::parse(look),
      None => ItemIconRender::Category,
    };
    let declaration: ItemIconDeclaration<'_> = ItemIconDeclaration {
      texture: picture.texture.as_deref(),
      sheet: picture
        .sheet
        .map(|ItemPicturePlace { column, row }| Rect::new(column, row, cells.columns, cells.rows)),
      render: &icon_render,
    };

    Some(Item {
      section: section.to_owned(),
      category: GameItemCategory::get_listed(definition.category),
      icon: ItemIcon {
        cells,
        source: ItemIconSource::find(section, declaration, has_file)?,
      },
      visual: definition.visual.as_deref().and_then(Item::locate_visual),
      icon_render,
      addons: None,
      light_color: ltx.section(section).and_then(Item::read_light_color),
    })
  }
}
