//! How slots carried to other cells are checked and painted.

use std::path::Path;

use image::{Rgba, RgbaImage};
use xrf_dds::DdsFile;
use xrf_error::XrfResult;
use xrf_item::ItemPlaceChange;
use xrf_math::Rect;
use xrf_texture::ImageFileWriter;

use super::fixtures::read_ltx;
use crate::composition::{EquipmentSheet, EquipmentSheetMoves};
use crate::equipment::EquipmentSprite;

/// Pixels a cell spans on the sheets painted here: one block.
const DENSITY: u32 = 4;

const RED: Rgba<u8> = Rgba([255, 0, 0, 255]);
const BLUE: Rgba<u8> = Rgba([0, 0, 255, 255]);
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
  match EquipmentSheetMoves::new(&list_sprites(), changes, 3, 1) {
    Ok(_) => String::from("accepted"),
    Err(error) => error.to_string(),
  }
}

#[test]
fn moves_every_item_of_a_slot_as_one() {
  assert!(refuse(&[change("ak", 0, 2)]).contains("'ak_up' shares the slot of 'ak'"));
  assert!(refuse(&[change("ak", 0, 2), change("ak_up", 0, 1)]).contains("share a slot"));
  assert_eq!(refuse(&[change("ak", 0, 2), change("ak_up", 0, 2)]), "accepted");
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
}

#[test]
fn paints_a_slot_where_it_goes_and_leaves_empty_sheet_where_it_was() -> XrfResult {
  let sprites: Vec<EquipmentSprite> = list_sprites();
  let changes: [ItemPlaceChange; 2] = [change("ak", 0, 2), change("ak_up", 0, 2)];
  let moves: EquipmentSheetMoves<'_> = EquipmentSheetMoves::new(&sprites, &changes, 3, 1)?;
  let colour = |column: u32, red: Rgba<u8>, blue: Rgba<u8>, rest: Rgba<u8>| match column / DENSITY {
    0 => red,
    1 => blue,
    _ => rest,
  };
  let sheet: RgbaImage = RgbaImage::from_fn(3 * DENSITY, DENSITY, |x, _| colour(x, RED, BLUE, EMPTY));
  let texture: DdsFile = ImageFileWriter::encode_dds(&sheet, EquipmentSheet::FORMAT, ImageFileWriter::UI_MIPMAPS)?;
  let moved: DdsFile = DdsFile::read_from_bytes(&moves.encode_texture(&texture, DENSITY, Path::new("sheet.dds"))?)?;

  assert_eq!(
    moved.decode_rgba(0)?,
    RgbaImage::from_fn(3 * DENSITY, DENSITY, |x, _| colour(x, EMPTY, BLUE, RED))
  );

  Ok(())
}
