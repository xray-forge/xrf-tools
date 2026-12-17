use xrf_ltx::Ltx;

use crate::icon::{ItemCells, ItemIcon, ItemIconSource};

const CELLS: &str = "inv_grid_width = 5\ninv_grid_height = 2\n";
const PLACE: &str = "inv_grid_x = 25\ninv_grid_y = 4\n";

/// The icon of `wpn_ak74` declaring `fields`, in a tree holding the files at `held`.
fn icon_of(fields: &str, held: &[&str]) -> Option<ItemIcon> {
  let ltx: Ltx = Ltx::read_from_str(&format!("[wpn_ak74]\n{fields}")).expect("the test config reads");

  ItemIcon::read("wpn_ak74", &ltx["wpn_ak74"], &|path| held.contains(&path.as_str()))
}

/// Where that icon's picture comes from: the texture of one with its own, else its place on the sheet.
fn describe(icon: Option<ItemIcon>) -> String {
  match icon.expect("the section has an icon").source {
    ItemIconSource::File { texture } => format!("file {}", texture.as_str()),
    ItemIconSource::Rendered { texture } => format!("rendered {}", texture.as_str()),
    ItemIconSource::Sheet { cells } => format!("sheet {} {}", cells.x, cells.y),
    ItemIconSource::Model => String::from("model"),
  }
}

#[test]
fn takes_its_own_file_then_a_rendered_picture_then_the_sheet() {
  let rendered: [&str; 1] = ["textures\\ui\\item_icons\\wpn_ak74.dds"];
  let own: String = format!("{CELLS}{PLACE}inv_icon = ui\\my_mod\\ak74\n");

  assert_eq!(
    describe(icon_of(&own, &rendered)),
    "file textures\\ui\\my_mod\\ak74.dds"
  );
  assert_eq!(
    describe(icon_of(&format!("{CELLS}{PLACE}"), &rendered)),
    "rendered textures\\ui\\item_icons\\wpn_ak74.dds"
  );
  assert_eq!(describe(icon_of(&format!("{CELLS}{PLACE}"), &[])), "sheet 25 4");
}

#[test]
fn shows_its_model_alone_where_it_has_no_picture_but_says_how_to_draw_one() {
  let render: &str = "inv_icon_render = icon_rifle\n";

  assert_eq!(describe(icon_of(&format!("{CELLS}{PLACE}{render}"), &[])), "sheet 25 4");
  assert_eq!(describe(icon_of(&format!("{CELLS}{render}"), &[])), "model");
  assert_eq!(
    icon_of(&format!("{CELLS}inv_icon_render =\n"), &[]),
    None,
    "an empty one names none"
  );
  assert_eq!(
    icon_of(&format!("{CELLS}inv_icon_render = none\n"), &[]),
    None,
    "one never drawn shows nothing"
  );
}

#[test]
fn takes_its_cells_whatever_its_picture_comes_from() {
  for fields in [
    format!("{CELLS}{PLACE}"),
    format!("{CELLS}inv_icon = ui\\my_mod\\ak74\n"),
  ] {
    assert_eq!(
      icon_of(&fields, &[]).expect("the section has an icon").cells,
      ItemCells { columns: 5, rows: 2 }
    );
  }
}

#[test]
fn has_none_without_cells_without_a_picture_or_where_it_is_refused() {
  assert_eq!(icon_of(PLACE, &[]), None);
  assert_eq!(
    icon_of("inv_grid_width = 0\ninv_grid_height = 1\ninv_icon = ui\\icon\n", &[]),
    None
  );
  assert_eq!(icon_of(CELLS, &[]), None);
  assert_eq!(
    icon_of(&format!("{CELLS}inv_grid_x = 1.5\ninv_grid_y = 1\n"), &[]),
    None,
    "the sheet has no place between cells"
  );
  assert_eq!(icon_of(&format!("{CELLS}{PLACE}$inventory_icon = false\n"), &[]), None);
}
