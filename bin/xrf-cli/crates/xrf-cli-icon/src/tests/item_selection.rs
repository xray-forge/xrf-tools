use xrf_item::{Item, ItemCategory};
use xrf_ltx::Ltx;

use crate::render_items::item_selection::ItemSelection;

/// A rifle and a medkit with models, and bread without one.
fn items() -> Vec<Item> {
  let cells: &str = "inv_grid_x = 0\ninv_grid_y = 0\ninv_grid_width = 1\ninv_grid_height = 1\n";
  let ltx: Ltx = Ltx::read_from_str(&format!(
    "[wpn_ak74]\nclass = WP_AK74\nvisual = weapons\\ak74\n{cells}\
     [medkit]\nclass = II_MEDKI\nvisual = equipments\\medkit\n{cells}\
     [bread]\nclass = II_FOOD\n{cells}"
  ))
  .expect("the sections read");

  Item::read_all(&ltx, &|_| false)
}

fn select(sections: &[&str], categories: &[ItemCategory]) -> Result<Vec<String>, String> {
  ItemSelection {
    sections: sections.iter().map(|it| String::from(*it)).collect(),
    categories: categories.to_vec(),
  }
  .select(&items(), |item| item.visual.is_some())
  .map(|items| items.into_iter().map(|it| it.section.clone()).collect())
  .map_err(|error| error.to_string())
}

#[test]
fn draws_every_item_with_a_model_unless_some_are_asked_for() {
  assert_eq!(select(&[], &[]).unwrap(), ["wpn_ak74", "medkit"]);
  assert_eq!(select(&[], &[ItemCategory::Rifles]).unwrap(), ["wpn_ak74"]);
  assert_eq!(
    select(&["medkit"], &[ItemCategory::Rifles]).unwrap(),
    ["wpn_ak74", "medkit"]
  );
}

#[test]
fn keeps_an_item_asked_for_by_name_to_tell_why_it_is_not_drawn() {
  assert_eq!(select(&["bread"], &[]).unwrap(), ["bread"]);
  assert!(select(&["wpn_gone"], &[]).unwrap_err().contains("wpn_gone"));
}
