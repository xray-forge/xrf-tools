//! The item catalog: which sections it lists, on which shelf, by what name and with which icon.

use xrf_game_config::SectionNames;
use xrf_game_definition::{DefinitionLayer, DefinitionLoader, DefinitionSource};
use xrf_game_inventory::ItemDefinitions;
use xrf_game_settings::GameItemPictureSource;
use xrf_icon_renderer::{IconRenderConfig, IconView, ModelShape};
use xrf_item::{Item, ItemCategory, ItemIconSource};
use xrf_ltx::Ltx;
use xrf_math::Rect;
use xrf_translation::TranslationTable;
use xrf_vfs::XrayLogicalPath;

use crate::catalog::game_catalog_item::GameCatalogItem;
use crate::catalog::game_item_catalog::GameItemCatalog;
use crate::catalog::game_item_icons::GameItemIcons;

/// What the items are, the look of one alone read from a config.
const DEFINITIONS: &str = "\
[item.food_base]
class = S_FOOD
category = food
weight = 0
cost = 0
is_listed = false
picture.columns = 1
picture.rows = 1
picture.sheet.column = 0
picture.sheet.row = 0

[item.bread]
class = S_FOOD
category = food
name = st_bread
description = st_bread_descr
weight = 0.3
cost = 10
picture.columns = 1
picture.rows = 1
picture.sheet.column = 2
picture.sheet.row = 1

[item.wpn_ak74]
class = WP_AK74
category = rifles
name = st_wpn_ak74
weight = 3
cost = 9000
picture.columns = 5
picture.rows = 2
picture.sheet.column = 0
picture.sheet.row = 4

[item.quest_flash]
class = S_FOOD
category = quest
name = st_quest_flash_untranslated
description = st_quest_flash_descr_untranslated
weight = 0
cost = 0
picture.columns = 1
picture.rows = 1
picture.sheet.column = 0
picture.sheet.row = 0

[item.ghost_item]
class = S_FOOD
weight = 0
cost = 0
";

/// The catalog of `definitions`, their looks read from `system` and their texts from `strings`.
fn catalog_of(definitions: &str, system: &str, strings: &TranslationTable) -> GameItemCatalog {
  let mut loader: DefinitionLoader = DefinitionLoader::new(&[DefinitionLayer {
    files: vec![DefinitionSource {
      path: String::from("items.ltx"),
      bytes: definitions.as_bytes().to_vec(),
    }],
  }]);
  let items: ItemDefinitions = ItemDefinitions::read(&mut loader, &SectionNames::default());

  assert_eq!(loader.finish().count_failures(), 0);

  GameItemCatalog::of_definitions(
    &items,
    &Ltx::read_from_str(system).unwrap(),
    strings,
    &|_| false,
    &|_| ModelShape::default(),
  )
}

fn catalog() -> GameItemCatalog {
  let mut strings: TranslationTable = TranslationTable::default();

  strings.insert("st_bread", "Bread");
  strings.insert("st_bread_descr", "%c[d_cyan]Fresh.%c[default]\\nKeeps a day.");
  strings.insert("st_wpn_ak74", "AK-74");

  catalog_of(DEFINITIONS, "", &strings)
}

#[test]
fn lists_items_with_a_picture_by_shelf_leaving_out_those_not_listed() {
  let catalog: GameItemCatalog = catalog();
  let listed: Vec<(&str, ItemCategory)> = catalog
    .get_items()
    .iter()
    .map(|item| (item.item.section.as_str(), item.item.category))
    .collect();

  assert_eq!(
    listed,
    [
      ("bread", ItemCategory::Food),
      ("quest_flash", ItemCategory::Quest),
      ("wpn_ak74", ItemCategory::Rifles),
    ]
  );
}

#[test]
fn names_and_describes_an_item_in_the_tables_language_and_finds_its_icon() {
  let catalog: GameItemCatalog = catalog();
  let bread: &GameCatalogItem = catalog.get("bread").unwrap();

  assert_eq!(bread.name, "Bread");
  assert_eq!(bread.description, ["Fresh.", "Keeps a day."]);
  assert_eq!(bread.describe_brief(), "0.30 kg, 10 RU");
  assert_eq!(
    bread.item.icon.source,
    ItemIconSource::Sheet {
      cells: Rect::new(2, 1, 1, 1)
    }
  );
  assert_eq!(
    catalog.get("quest_flash").unwrap().name,
    "quest_flash",
    "an untranslated name shows the section, never the string's ID"
  );
  assert!(
    catalog.get("quest_flash").unwrap().description.is_empty(),
    "an untranslated description shows none"
  );
}

#[test]
fn draws_an_items_model_unless_its_tree_chose_a_picture_whatever_kind_it_is() {
  let mut rifle: GameCatalogItem = catalog().get("wpn_ak74").unwrap().clone();

  rifle.item.visual = Some(XrayLogicalPath::new("meshes\\wpn_ak74.ogf").unwrap());

  let is_drawn = |source: GameItemPictureSource, change: &dyn Fn(&mut Item)| -> bool {
    let mut listed: GameCatalogItem = rifle.clone();

    change(&mut listed.item);

    GameItemIcons::is_drawn(&listed, source)
  };
  let own = |item: &mut Item| {
    item.icon.source = ItemIconSource::File {
      texture: XrayLogicalPath::new("textures\\ui\\ak74.dds").unwrap(),
    }
  };

  assert!(is_drawn(GameItemPictureSource::Model, &|_| {}));
  assert!(is_drawn(GameItemPictureSource::Model, &|item| item.category = ItemCategory::Ammo));
  assert!(!is_drawn(GameItemPictureSource::Model, &|item| item.visual = None));
  assert!(!is_drawn(GameItemPictureSource::Model, &own));
  assert!(!is_drawn(GameItemPictureSource::Sheet, &|_| {}));
  assert!(
    is_drawn(GameItemPictureSource::Sheet, &|item| item.icon.source =
      ItemIconSource::Model),
    "nothing else of it shows"
  );
  assert!(
    !GameItemIcons::is_drawn(
      &GameCatalogItem {
        render: None,
        ..rifle.clone()
      },
      GameItemPictureSource::Model
    ),
    "its configs keep its picture"
  );
}

#[test]
fn draws_an_item_as_the_look_it_names_says_or_as_its_category_where_that_is_wrong() {
  let render_of = |look: &str, system: &str| -> Option<IconRenderConfig> {
    let rifle: String = format!(
      "[item.wpn_gold]\nclass = WP_AK74\ncategory = rifles\nweight = 3\ncost = 1\npicture.columns = 5\n\
       picture.rows = 2\npicture.sheet.column = 0\npicture.sheet.row = 4\n{look}\n"
    );

    catalog_of(&rifle, system, &TranslationTable::default())
      .get("wpn_gold")
      .expect("the rifle is listed")
      .render
      .clone()
  };
  let gold: &str = "picture.model_look = icon_gold";

  assert_eq!(render_of("picture.is_model_drawn = false", ""), None);
  assert_eq!(
    render_of(gold, "[icon_gold]\nyaw = 10\n").expect("drawn").view.yaw,
    10.0
  );

  for wrong in ["[icon_gold]\nyaw = 999\n", "[icon_gold]\nyaww = 10\n", ""] {
    assert_eq!(render_of(gold, wrong), Some(IconRenderConfig::from(IconView::WEAPON)));
  }
}
