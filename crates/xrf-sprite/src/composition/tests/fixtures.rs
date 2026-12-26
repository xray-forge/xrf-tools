use xrf_item::Item;
use xrf_ltx::Ltx;

/// Creates a config of sections `(name, class, cell, rest)`, each one cell of the sheet's first row; `visual` is the
/// name unless `rest` sets another.
pub(super) fn read_ltx(sections: &[(&str, &str, u32, &str)]) -> Ltx {
  let text: String = sections
    .iter()
    .map(|(name, class, column, rest)| {
      let visual: String = if rest.contains("visual") {
        String::new()
      } else {
        format!("visual = {name}\n")
      };

      format!(
        "[{name}]\nclass = {class}\ninv_grid_x = {column}\ninv_grid_y = 0\ninv_grid_width = 1\ninv_grid_height = 1\n\
         {visual}{rest}\n"
      )
    })
    .collect();

  Ltx::read_from_str(&text).expect("the sections read")
}

pub(super) fn read_items(ltx: &Ltx) -> Vec<Item> {
  Item::read_all(ltx, &|path| path.as_str().ends_with("item_icons\\baked.dds"))
}
