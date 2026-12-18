//! The item catalog: which sections it lists, on which shelf, by what name and with which icon.

use xrf_game_config::ConfigFile;
use xrf_game_settings::GameItemPictureSource;
use xrf_icon_renderer::{IconRenderConfig, IconView, ModelShape};
use xrf_item::{Item, ItemCategory, ItemIconSource};
use xrf_math::Rect;
use xrf_translation::TranslationTable;
use xrf_vfs::XrayLogicalPath;

use crate::catalog::game_catalog_item::GameCatalogItem;
use crate::catalog::game_item_catalog::GameItemCatalog;
use crate::catalog::game_item_icons::GameItemIcons;

const SYSTEM: &str = "\
[food_base]
class = II_FOOD
inv_grid_x = 0
inv_grid_y = 0
inv_grid_width = 1
inv_grid_height = 1

[bread]
$spawn = food\\bread
class = II_FOOD
inv_name = st_bread
description = st_bread_descr
inv_weight = 0.3
cost = 10
inv_grid_x = 2
inv_grid_y = 1
inv_grid_width = 1
inv_grid_height = 1

[wpn_ak74]
$spawn = weapons\\ak74
class = WP_AK74
kind = w_rifle
inv_name = st_wpn_ak74
inv_grid_x = 0
inv_grid_y = 4
inv_grid_width = 5
inv_grid_height = 2

[wpn_ak74_worn]
$spawn = weapons\\ak74_worn
class = WP_AK74
kind = w_rifle
parent_section = wpn_ak74
inv_grid_x = 0
inv_grid_y = 4
inv_grid_width = 5
inv_grid_height = 2

[quest_flash]
$spawn = quest\\flash
class = II_FOOD
inv_name = st_quest_flash_untranslated
description = st_quest_flash_descr_untranslated
quest_item = true
inv_grid_x = 0
inv_grid_y = 0
inv_grid_width = 1
inv_grid_height = 1

[ghost_item]
$spawn = food\\ghost
class = II_FOOD
inv_grid_x = 0
inv_grid_y = 0
inv_grid_width = 0
inv_grid_height = 0

[stalker]
$spawn = characters\\stalker
class = AI_STL_S
inv_grid_x = 0
inv_grid_y = 0
inv_grid_width = 1
inv_grid_height = 1
";

fn catalog() -> GameItemCatalog {
  let mut strings: TranslationTable = TranslationTable::default();

  strings.insert("st_bread", "Bread");
  strings.insert("st_bread_descr", "%c[d_cyan]Fresh.%c[default]\\nKeeps a day.");
  strings.insert("st_wpn_ak74", "AK-74");

  GameItemCatalog::of_system(
    &ConfigFile::parse("system.ltx", SYSTEM).unwrap(),
    &strings,
    &|_| false,
    &|_| ModelShape::default(),
  )
}

#[test]
fn lists_spawnable_items_with_a_picture_by_shelf_leaving_out_templates_variants_and_what_is_no_item() {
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
    "an untranslated inv_name shows the section, never the string's ID"
  );
  assert!(
    catalog.get("quest_flash").unwrap().description.is_empty(),
    "an untranslated description shows none"
  );
  assert!(catalog.get("stalker").is_none());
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
fn draws_an_item_as_its_section_says_or_as_its_category_where_that_is_wrong() {
  let render_of = |name: &str, section: &str| -> Option<IconRenderConfig> {
    let system: String = format!(
      "{SYSTEM}\n[wpn_gold]\n$spawn = weapons\\gold\nclass = WP_AK74\nkind = w_rifle\ninv_grid_x = 0\n\
       inv_grid_y = 4\ninv_grid_width = 5\ninv_grid_height = 2\ninv_icon_render = {name}\n\n{section}"
    );
    let strings: TranslationTable = TranslationTable::default();

    GameItemCatalog::of_system(
      &ConfigFile::parse("system.ltx", &system).unwrap(),
      &strings,
      &|_| false,
      &|_| ModelShape::default(),
    )
    .get("wpn_gold")
    .expect("the rifle is listed")
    .render
    .clone()
  };

  assert_eq!(render_of("none", ""), None);
  assert_eq!(
    render_of("icon_gold", "[icon_gold]\nyaw = 10\n")
      .expect("drawn")
      .view
      .yaw,
    10.0
  );

  for wrong in ["[icon_gold]\nyaw = 999\n", "[icon_gold]\nyaww = 10\n", ""] {
    assert_eq!(
      render_of("icon_gold", wrong),
      Some(IconRenderConfig::from(IconView::WEAPON))
    );
  }
}
