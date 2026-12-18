//! How slots carried to other cells are checked and painted.

use std::path::Path;
use std::sync::Arc;

use image::{Rgba, RgbaImage};
use xrf_dds::DdsFile;
use xrf_error::XrfResult;
use xrf_item::ItemPlaceChange;
use xrf_math::Rect;
use xrf_texture::ImageFileWriter;

use super::fixtures::read_ltx;
use crate::composition::{EquipmentItemPicture, EquipmentSheet, EquipmentSheetMoves, EquipmentSheetSize};
use crate::equipment::EquipmentSprite;

/// Pixels a cell spans on the sheets painted here: one block.
const DENSITY: u32 = 4;

const RED: Rgba<u8> = Rgba([255, 0, 0, 255]);
const BLUE: Rgba<u8> = Rgba([0, 0, 255, 255]);
const WHITE: Rgba<u8> = Rgba([255, 255, 255, 255]);
const EMPTY: Rgba<u8> = Rgba([0; 4]);

/// Two rifles sharing the first cell, and a pistol in the second, of a row of three.
fn list_sprites() -> Vec<EquipmentSprite> {
  EquipmentSprite::new_list_from_ltx(&read_ltx(&[
    ("ak", "WP_AK74", 0, ""),
    ("ak_up", "WP_AK74", 0, ""),
    ("pm", "WP_PM", 1, ""),
  ]))
}

fn change(section: &str, from: u32, to: u32) -> ItemPlaceChange {
  ItemPlaceChange {
    section: String::from(section),
    read: Rect::new(from, 0, 1, 1),
    place: Rect::new(to, 0, 1, 1),
  }
}

fn refuse(changes: &[ItemPlaceChange]) -> String {
  match EquipmentSheetMoves::new(&list_sprites(), changes, EquipmentSheetSize { columns: 3, rows: 1 }) {
    Ok(_) => String::from("accepted"),
    Err(error) => error.to_string(),
  }
}

#[test]
fn lets_items_of_a_slot_leave_it_together_or_apart() {
  assert_eq!(refuse(&[change("ak", 0, 2), change("ak_up", 0, 2)]), "accepted");
  assert_eq!(refuse(&[change("pm", 1, 2), change("ak", 0, 1)]), "accepted");
  assert_eq!(
    refuse(&[change("pm", 1, 2), change("ak", 0, 1), change("ak_up", 0, 0)]),
    "accepted"
  );
  // Laid where it is read, it stays with the rest.
  assert_eq!(refuse(&[change("ak", 0, 0)]), "accepted");
}

#[test]
fn refuses_a_sheet_shrunk_off_a_slot_that_stays() {
  let shrunk =
    |columns: u32| EquipmentSheetMoves::new(&list_sprites(), &[], EquipmentSheetSize { columns, rows: 1 }).map(|_| ());

  assert!(shrunk(2).is_ok());
  assert!(
    shrunk(1)
      .unwrap_err()
      .to_string()
      .contains("'pm' would lie off the sheet")
  );
}

#[test]
fn refuses_a_slot_off_the_sheet_or_over_another() {
  assert!(refuse(&[change("pm", 1, 3)]).contains("'pm' would lie off the sheet"));
  assert!(refuse(&[change("pm", 1, 0)]).contains("'pm' would lie over 'ak'"));
  assert!(refuse(&[change("pm", 2, 0)]).contains("does not lie where it was read"));
  // Into the place another leaves at the same time.
  assert_eq!(
    refuse(&[change("pm", 1, 0), change("ak", 0, 2), change("ak_up", 0, 2)]),
    "accepted"
  );
  // Over another leaving it for elsewhere.
  assert!(refuse(&[change("pm", 1, 2), change("ak", 0, 2)]).contains("'pm' would lie over 'ak'"));
}

/// A row of four cells painted as `changes` move them, the rifles' cell red and the pistol's blue.
fn paint(changes: &[ItemPlaceChange]) -> XrfResult<Vec<Rgba<u8>>> {
  paint_given(changes, Vec::new())
}

/// [`paint`] with `pictures` given to items.
fn paint_given(changes: &[ItemPlaceChange], pictures: Vec<EquipmentItemPicture>) -> XrfResult<Vec<Rgba<u8>>> {
  let sprites: Vec<EquipmentSprite> = list_sprites();
  let moves: EquipmentSheetMoves<'_> =
    EquipmentSheetMoves::new(&sprites, changes, EquipmentSheetSize { columns: 4, rows: 1 })?.with_pictures(pictures);
  let colours: Vec<Rgba<u8>> = row([RED, BLUE, EMPTY, EMPTY]);
  let sheet: RgbaImage = RgbaImage::from_fn(4 * DENSITY, DENSITY, |x, _| colours[x as usize]);
  let texture: DdsFile = ImageFileWriter::encode_dds(&sheet, EquipmentSheet::FORMAT, ImageFileWriter::UI_MIPMAPS)?;
  let moved: RgbaImage =
    DdsFile::read_from_bytes(&moves.encode_texture(&texture, DENSITY, Path::new("sheet.dds"))?)?.decode_rgba(0)?;

  Ok((0..moved.width()).map(|x| *moved.get_pixel(x, 0)).collect())
}

/// A row of four cells, `colours` across.
fn row(colours: [Rgba<u8>; 4]) -> Vec<Rgba<u8>> {
  colours.iter().flat_map(|colour| [*colour; DENSITY as usize]).collect()
}

#[test]
fn paints_a_slot_where_it_goes_and_leaves_empty_sheet_where_it_was() -> XrfResult {
  assert_eq!(
    paint(&[change("ak", 0, 2), change("ak_up", 0, 2)])?,
    row([EMPTY, BLUE, RED, EMPTY])
  );

  Ok(())
}

#[test]
fn gives_an_item_leaving_a_slot_a_copy_of_its_picture_and_leaves_the_rest_as_it_was() -> XrfResult {
  assert_eq!(paint(&[change("ak", 0, 2)])?, row([RED, BLUE, RED, EMPTY]));
  // The last to leave takes a copy too, and the slot is empty sheet.
  assert_eq!(
    paint(&[change("ak", 0, 2), change("ak_up", 0, 3)])?,
    row([EMPTY, BLUE, RED, RED])
  );

  Ok(())
}

#[test]
fn paints_a_picture_given_to_an_item_wherever_it_lies_scaled_to_its_cells() -> XrfResult {
  let picture = |section: &str| EquipmentItemPicture {
    section: String::from(section),
    image: Arc::new(RgbaImage::from_pixel(2, 2, WHITE)),
  };

  assert_eq!(
    paint_given(&[change("pm", 1, 3)], vec![picture("pm")])?,
    row([RED, EMPTY, EMPTY, WHITE])
  );
  // Given to one item of a shared slot, it goes with that item alone.
  assert_eq!(
    paint_given(&[change("ak", 0, 2)], vec![picture("ak")])?,
    row([RED, BLUE, WHITE, EMPTY])
  );

  Ok(())
}
