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

/// Listed items of a tree with their names, descriptions and icon sources, for the player's screens and the tools.
///
/// It is read once per tree and never by the loop. It holds no pixels: `GameItemIcons` decodes the pictures.
#[derive(Debug, Default)]
pub struct GameItemCatalog {
  /// Items by category, then name, then section.
  items: Vec<GameCatalogItem>,
  /// Index of each item in `items`, by section.
  sections: HashMap<String, usize>,
  /// Layout of the tree's inventory sheet, which the icons on it are cut by.
  sheet: ItemIconSheet,
}

impl GameItemCatalog {
  /// Section and key of the language the tree's string tables are read in (`localization.ltx`).
  const LANGUAGE_SECTION: &'static str = "string_table";
  const LANGUAGE_KEY: &'static str = "language";

  /// Language read when the tree names none.
  const DEFAULT_LANGUAGE: &'static str = "eng";

  /// Path prefix of a language's string table directory, completed by the language's name.
  const TEXT_DIRECTORY: &'static str = "configs\\text\\";

  /// Reads the catalog of the listed items of `definitions` that have a picture, with their looks from `configs`.
  ///
  /// A string table that does not read is logged and leaves names untranslated. A sheet layout that does not read is
  /// logged and replaced by X-Ray's.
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

  /// Creates the catalog of the items of `definitions`, with looks from `ltx` and texts from `strings`.
  ///
  /// `has_file` returns whether the tree holds a file, and `find_shape` returns the shape of one of its models.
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
          ..Self::read_item(section, definition, has_file)?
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

  /// Creates a catalog of `items`, which must be in listing order.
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

  /// Returns the layout of the tree's inventory sheet.
  pub(crate) fn get_sheet(&self) -> ItemIconSheet {
    self.sheet
  }

  /// Returns every item, in listing order.
  pub fn get_items(&self) -> &[GameCatalogItem] {
    &self.items
  }

  /// Returns the item of `section`, or `None` when the catalog does not list it.
  pub(crate) fn get(&self, section: &str) -> Option<&GameCatalogItem> {
    self.sections.get(section).and_then(|index| self.items.get(*index))
  }

  /// Reads how `ltx` draws `item`'s icon from a model, or `None` when it forbids that.
  ///
  /// A section that does not read is logged, and its icon is drawn as its category's.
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

  /// Reads the language of the tree's string tables from `[string_table]`, English by default.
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

  /// Creates the item of `section` from its `definition`, without the addons, or `None` when it has no picture.
  fn read_item(
    section: &str,
    definition: &ItemDefinition,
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
      light_color: picture.light_color.map(Into::into),
    })
  }
}
