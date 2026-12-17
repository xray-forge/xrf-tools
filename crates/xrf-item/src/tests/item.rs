use xrf_ltx::Ltx;

use crate::item::{Item, ItemCategory};

const CELLS: &str = "inv_grid_x = 0\ninv_grid_y = 0\ninv_grid_width = 1\ninv_grid_height = 1\n";

/// An item of one cell declaring `fields` beside it.
fn item_with(fields: &str) -> Item {
  let ltx: Ltx = Ltx::read_from_str(&format!("[item]\n{CELLS}{fields}")).expect("the test config reads");

  Item::read(&ltx, "item", &|_| false).expect("the section has an icon")
}

#[test]
fn lists_the_sections_with_an_icon_in_the_order_declared() {
  let ltx: Ltx = Ltx::read_from_str(&format!(
    "[wpn_pm]\n{CELLS}[settings]\nvalue = 1\n[af_base]\n$inventory_icon = false\n{CELLS}[bread]\nclass = II_FOOD\n{CELLS}"
  ))
  .expect("the test config reads");
  let items: Vec<Item> = Item::read_all(&ltx, &|_| false);

  assert_eq!(
    items
      .iter()
      .map(|item| (item.section.as_str(), item.category))
      .collect::<Vec<_>>(),
    [("wpn_pm", ItemCategory::Other), ("bread", ItemCategory::Food)]
  );
}

#[test]
fn names_the_model_an_item_lies_in_the_world_as() {
  let visual_of = |fields: &str| -> Option<String> { item_with(fields).visual.map(|path| path.as_str().to_owned()) };

  assert_eq!(
    visual_of("visual = dynamics\\Weapons/wpn_ak74.ogf\n").as_deref(),
    Some("meshes\\dynamics\\weapons\\wpn_ak74.ogf")
  );
  assert_eq!(
    visual_of("visual = dynamics\\wpn_ak74\n").as_deref(),
    Some("meshes\\dynamics\\wpn_ak74.ogf"),
    "a name without its extension is read as the engine reads it"
  );
  assert_eq!(visual_of(""), None);
  assert_eq!(visual_of("visual =\n"), None);
}

#[test]
fn carries_the_addons_of_a_weapon_alone() {
  assert_eq!(item_with("class = II_MEDKI\n").addons, None);

  let weapon: Item = item_with(
    "scope_status = 2\nscopes_sect = scope_item\n\n[scope_item]\nscope_name = scope\nscope_x = 1\nscope_y = 2\n",
  );

  assert_eq!(
    weapon.addons.expect("a weapon's addons").slots[0].addons[0].section,
    "scope"
  );
}
