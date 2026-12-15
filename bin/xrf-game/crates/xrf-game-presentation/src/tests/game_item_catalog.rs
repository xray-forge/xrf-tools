//! The item catalog: which sections it lists, on which shelf, by what name, and pictures cut by cells.

use xrf_game_config::ConfigFile;
use xrf_game_overlay::OverlayImage;
use xrf_translation::TranslationTable;

use crate::catalog::game_catalog_item::GameCatalogItem;
use crate::catalog::game_item_catalog::GameItemCatalog;
use crate::catalog::game_item_category::GameItemCategory;
use crate::catalog::game_item_picture::GameItemPicture;
use crate::catalog::game_item_pictures::GameItemPictures;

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

  GameItemCatalog::of_system(&ConfigFile::parse("system.ltx", SYSTEM).unwrap(), &strings)
}

#[test]
fn lists_spawnable_items_with_a_picture_by_shelf_leaving_out_templates_variants_and_what_is_no_item() {
  let catalog: GameItemCatalog = catalog();
  let listed: Vec<(&str, GameItemCategory)> = catalog
    .get_items()
    .iter()
    .map(|item| (item.section.as_str(), item.category))
    .collect();

  assert_eq!(
    listed,
    [
      ("bread", GameItemCategory::Food),
      ("quest_flash", GameItemCategory::Quest),
      ("wpn_ak74", GameItemCategory::Rifles),
    ]
  );
}

#[test]
fn names_and_describes_an_item_in_the_tables_language_and_sizes_its_picture_in_cells() {
  let catalog: GameItemCatalog = catalog();
  let bread: &GameCatalogItem = catalog.get("bread").unwrap();

  assert_eq!(bread.name, "Bread");
  assert_eq!(bread.description, ["Fresh.", "Keeps a day."]);
  assert_eq!(bread.describe_brief(), "0.30 kg, 10 RU");
  assert_eq!(
    bread.picture,
    GameItemPicture {
      x: 2,
      y: 1,
      width: 1,
      height: 1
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
fn sorts_a_section_by_kind_then_weapon_class_then_class() {
  assert_eq!(
    GameItemCategory::detect(Some("w_smg"), None, "WP_AK74"),
    GameItemCategory::Smg
  );
  assert_eq!(
    GameItemCategory::detect(None, Some("sniper_rifle"), "WP_AK74"),
    GameItemCategory::SniperRifles
  );
  assert_eq!(
    GameItemCategory::detect(None, None, " WP_PM "),
    GameItemCategory::Pistols
  );
  assert_eq!(
    GameItemCategory::detect(Some("unknown"), None, "NOPE"),
    GameItemCategory::Other
  );
}

#[test]
fn cuts_a_pictures_cells_at_the_sheets_own_resolution() {
  // A sheet of 4 by 2 cells, 2 pixels a cell, each pixel's red its column and green its row.
  let sheet: OverlayImage = OverlayImage {
    width: 8,
    height: 4,
    rgba: (0..4u8)
      .flat_map(|y| (0..8u8).flat_map(move |x| [x, y, 0, 255]))
      .collect(),
  };
  let picture = |x: u32, y: u32, width: u32| GameItemPicture { x, y, width, height: 1 };
  let cut: OverlayImage = GameItemPictures::cut(&sheet, 2, &picture(1, 1, 2)).unwrap();

  assert_eq!((cut.width, cut.height), (4, 2));
  assert_eq!(
    &cut.rgba[..4],
    [2, 2, 0, 255],
    "starts at the second cell's first pixel"
  );
  assert_eq!(&cut.rgba[cut.rgba.len() - 4..], [5, 3, 0, 255]);
  assert!(
    GameItemPictures::cut(&sheet, 2, &picture(3, 1, 2)).is_none(),
    "runs off the sheet"
  );
}
