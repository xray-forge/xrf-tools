use xrf_ltx::Ltx;

use crate::item::{ITEM_CATEGORIES, ItemCategory};

fn category_of(fields: &str) -> ItemCategory {
  let ltx: Ltx = Ltx::read_from_str(&format!("[item]\n{fields}")).expect("the test config reads");

  ItemCategory::of_section(&ltx["item"])
}

#[test]
fn sorts_a_section_by_quest_then_kind_then_weapon_class_then_class() {
  assert_eq!(category_of("quest_item = true\nkind = w_smg\n"), ItemCategory::Quest);
  assert_eq!(
    category_of("quest_item = false\nkind = w_smg\nclass = WP_AK74\n"),
    ItemCategory::Smg
  );
  assert_eq!(
    category_of("weapon_class = sniper_rifle\nclass = WP_AK74\n"),
    ItemCategory::SniperRifles
  );
  assert_eq!(category_of("class = WP_PM\n"), ItemCategory::Pistols);
  assert_eq!(
    category_of("kind = unknown\nclass = E_HLMET\n"),
    ItemCategory::Helmets,
    "a kind that places nothing leaves the class to answer"
  );
  assert_eq!(category_of("kind = unknown\nclass = NOPE\n"), ItemCategory::Other);
  assert_eq!(category_of(""), ItemCategory::Other);
}

#[test]
fn tells_weapon_addons_devices_and_weapons_no_list_names() {
  assert_eq!(category_of("class = WP_SCOPE\n"), ItemCategory::WeaponAddons);
  assert_eq!(category_of("class = W_SILENC\n"), ItemCategory::WeaponAddons);
  assert_eq!(category_of("class = S_PDA\n"), ItemCategory::Devices);
  assert_eq!(category_of("class = S_EXPLO\n"), ItemCategory::Explosives);
  assert_eq!(category_of("class = W_MODDED\n"), ItemCategory::WeaponsMiscellaneous);
}

#[test]
fn lists_every_category_once_in_the_order_they_sort() {
  assert!(
    ITEM_CATEGORIES
      .windows(2)
      .all(|pair| pair[0].category < pair[1].category)
  );
  assert_eq!(ITEM_CATEGORIES.len(), ItemCategory::Other as usize + 1);
}

#[test]
fn names_each_category_apart_in_snake_case() {
  let mut keys: Vec<&str> = ITEM_CATEGORIES.iter().map(|entry| entry.category.get_key()).collect();

  assert_eq!(ItemCategory::OutfitsLight.get_key(), "outfits_light");
  assert_eq!(ItemCategory::Smg.get_key(), "smg");
  assert!(
    keys
      .iter()
      .all(|key| key.chars().all(|it| it.is_ascii_lowercase() || it == '_'))
  );

  let count: usize = keys.len();

  keys.sort_unstable();
  keys.dedup();
  assert_eq!(keys.len(), count, "no two categories share a name");
}
