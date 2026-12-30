//! Item catalog: the listed items with their shelves, names and icons.

use xrf_definition::{DefinitionLayer, DefinitionSource};
use xrf_game_definition::DefinitionLoader;
use xrf_game_objects::EntityName;
use xrf_game_settings::GameItemPictureSource;
use xrf_game_state::GameDefinitions;
use xrf_icon_renderer::{IconRenderConfig, IconView, ModelShape};
use xrf_item::{Item, ItemCategory, ItemIconSource};
use xrf_ltx::Ltx;
use xrf_math::Rect;
use xrf_translation::TranslationTable;
use xrf_vfs::XrayLogicalPath;

use crate::catalog::game_catalog_item::GameCatalogItem;
use crate::catalog::game_item_catalog::GameItemCatalog;
use crate::catalog::game_item_icons::GameItemIcons;

const DEFINITIONS: &str = "\
[entity.food_base]
item = food_base

[item.food_base]
type = consumable
category = food
weight = 0
cost = 0
is_listed = false
picture.columns = 1
picture.rows = 1
picture.sheet.column = 0
picture.sheet.row = 0

[entity.bread]
item = bread

[item.bread]
type = consumable
category = food
name = st_bread
description = st_bread_descr
weight = 0.3
cost = 10
picture.columns = 1
picture.rows = 1
picture.sheet.column = 2
picture.sheet.row = 1

[entity.wpn_ak74]
item = wpn_ak74

[item.wpn_ak74]
type = firearm
category = rifles
name = st_wpn_ak74
weight = 3
cost = 9000
picture.columns = 5
picture.rows = 2
picture.sheet.column = 0
picture.sheet.row = 4

[entity.quest_flash]
item = quest_flash

[item.quest_flash]
type = consumable
category = quest
name = st_quest_flash_untranslated
description = st_quest_flash_descr_untranslated
weight = 0
cost = 0
picture.columns = 1
picture.rows = 1
picture.sheet.column = 0
picture.sheet.row = 0

[entity.ghost_item]
item = ghost_item

[item.ghost_item]
type = consumable
weight = 0
cost = 0
";

fn catalog_of(definitions: &str, system: &str, strings: &TranslationTable) -> GameItemCatalog {
  let mut loader: DefinitionLoader = DefinitionLoader::new(
    GameDefinitions::list_kinds(),
    &[DefinitionLayer {
      files: vec![DefinitionSource {
        path: String::from("items.ltx"),
        bytes: definitions.as_bytes().to_vec(),
      }],
    }],
  );
  let definitions: GameDefinitions = GameDefinitions::read(&mut loader, None);

  assert_eq!(loader.finish().count_failures(), 0);

  GameItemCatalog::of_definitions(
    &definitions,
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
  let bread: &GameCatalogItem = catalog.get(&EntityName::new("bread")).unwrap();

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
    catalog.get(&EntityName::new("quest_flash")).unwrap().name,
    "quest_flash",
    "an untranslated name shows the entity, never the string's ID"
  );
  assert!(
    catalog
      .get(&EntityName::new("quest_flash"))
      .unwrap()
      .description
      .is_empty(),
    "an untranslated description shows none"
  );
}

#[test]
fn draws_an_items_model_unless_its_tree_chose_a_picture_whatever_kind_it_is() {
  let mut rifle: GameCatalogItem = catalog().get(&EntityName::new("wpn_ak74")).unwrap().clone();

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
      "[entity.wpn_gold]\nitem = wpn_gold\n[item.wpn_gold]\ntype = firearm\ncategory = rifles\nweight = 3\ncost = 1\npicture.columns = 5\n\
       picture.rows = 2\npicture.sheet.column = 0\npicture.sheet.row = 4\n{look}\n"
    );

    catalog_of(&rifle, system, &TranslationTable::default())
      .get(&EntityName::new("wpn_gold"))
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
