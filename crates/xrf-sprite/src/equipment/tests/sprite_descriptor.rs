use xrf_ltx::Ltx;

use crate::equipment::InventorySpriteDescriptor;
use crate::sheet::{SpriteRect, SpriteSheet};

fn descriptor_for(ltx: &str, section: &str) -> Option<InventorySpriteDescriptor> {
  let ltx: Ltx = Ltx::read_from_str(ltx).expect("test LTX is valid");

  InventorySpriteDescriptor::new_optional_from_section(section, &ltx[section])
}

#[test]
fn describes_sections_that_opt_in() {
  let descriptor: InventorySpriteDescriptor = descriptor_for(
    "[wpn_ak74]\n\
     $inventory_icon = true\n\
     inv_grid_x = 25\n\
     inv_grid_y = 4\n\
     inv_grid_width = 5\n\
     inv_grid_height = 2\n",
    "wpn_ak74",
  )
  .expect("expect an opted in section to describe an icon");

  assert_eq!(descriptor.x, 25);
  assert_eq!(descriptor.y, 4);
  assert_eq!(descriptor.w, 5);
  assert_eq!(descriptor.h, 2);
}

#[test]
fn ignores_grid_fields_without_opt_in() {
  assert!(
    descriptor_for(
      "[some_section]\n\
       inv_grid_x = 25\n\
       inv_grid_y = 4\n\
       inv_grid_width = 5\n\
       inv_grid_height = 2\n",
      "some_section",
    )
    .is_none(),
    "Expect grid fields alone not to declare an icon, so adding them cannot pack an asset"
  );
}

#[test]
fn ignores_sections_that_opt_out() {
  assert!(
    descriptor_for(
      "[af_base]\n\
       $inventory_icon = false\n\
       inv_grid_x = 0\n\
       inv_grid_y = 0\n\
       inv_grid_width = 1\n\
       inv_grid_height = 1\n",
      "af_base",
    )
    .is_none(),
    "Expect an explicit opt out to be honoured even when the section is grid complete"
  );
}

fn ltx_for(slots: &[(u32, u32, u32, u32)]) -> Ltx {
  let mut source: String = String::new();

  for (index, (x, y, w, h)) in slots.iter().enumerate() {
    source.push_str(&format!(
      "[section_{index}]\n\
       $inventory_icon = true\n\
       inv_grid_x = {x}\n\
       inv_grid_y = {y}\n\
       inv_grid_width = {w}\n\
       inv_grid_height = {h}\n\n"
    ));
  }

  Ltx::read_from_str(&source).expect("test LTX is valid")
}

fn rects_of(slots: &[(u32, u32, u32, u32)]) -> Vec<SpriteRect> {
  InventorySpriteDescriptor::new_list_from_ltx(&ltx_for(slots))
    .iter()
    .map(InventorySpriteDescriptor::get_rect)
    .collect()
}

#[test]
fn places_an_icon_by_cells_of_fifty_pixels() {
  assert_eq!(
    rects_of(&[(25, 4, 5, 2)]),
    [SpriteRect {
      x: 1250,
      y: 200,
      w: 250,
      h: 100
    }]
  );
}

#[test]
fn saturates_a_place_whose_pixels_pass_u32() {
  // 85,899,346 columns of 50 pixels wrap a `u32` to 4, which would place the icon back inside the sheet.
  let rects: Vec<SpriteRect> = rects_of(&[(85_899_346, 0, 1, 1)]);

  assert_eq!((rects[0].x, rects[0].get_right()), (u32::MAX, u32::MAX));
  assert!(SpriteSheet::measure(rects).is_err());
}

#[test]
fn lays_out_the_widest_grid_under_the_size_limit() {
  // 655 columns end at 32,750 pixels, aligned to 32,752; a 656th passes 32K.
  assert_eq!(
    SpriteSheet::measure(rects_of(&[(654, 1, 1, 1)])).expect("the widest sheet under 32K"),
    (32_752, 100)
  );
  assert!(SpriteSheet::measure(rects_of(&[(655, 0, 1, 1)])).is_err());
}

#[test]
fn requires_grid_fields_even_when_opted_in() {
  assert!(
    descriptor_for(
      "[af_base]\n\
       $inventory_icon = true\n\
       inv_grid_width = 1\n\
       inv_grid_height = 1\n",
      "af_base",
    )
    .is_none(),
    "Expect a section without grid position not to describe an icon"
  );
}
