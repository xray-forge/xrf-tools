use std::path::Path;

use image::RgbaImage;
use xrf_dds::{DdsBasePatch, DdsFile, DdsPng};
use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_item::ItemPlaceChange;
use xrf_math::Rect;

use crate::composition::{EquipmentSheet, EquipmentSheetEntry};
use crate::equipment::EquipmentSprite;

/// One slot carried to other cells, and the item that names it.
#[derive(Clone, Debug)]
struct EquipmentSlotMove<'a> {
  section: &'a str,
  from: Rect<u32>,
  to: Rect<u32>,
}

/// Slots of a sheet carried to other cells at once, as items laid elsewhere say: every item of a slot goes with it, and
/// no slot lands off the sheet or over another. A slot carries its picture, so nothing is drawn again; what it leaves
/// is empty sheet, but where a slot left in place still covers it.
pub struct EquipmentSheetMoves<'a> {
  /// Every slot left where it lies, by the first item of it.
  kept: Vec<&'a EquipmentSprite>,
  moves: Vec<EquipmentSlotMove<'a>>,
}

impl<'a> EquipmentSheetMoves<'a> {
  /// The moves `changes` make of the slots of `sprites` on a sheet `columns` by `rows` cells large.
  ///
  /// # Errors
  ///
  /// Returns an error naming the item when it lies on no slot or not where it was read, when items of one slot go two
  /// ways or one of them stays, and when a slot would lie off the sheet or over another.
  pub fn new(
    sprites: &'a [EquipmentSprite],
    changes: &'a [ItemPlaceChange],
    columns: u32,
    rows: u32,
  ) -> XrfResult<Self> {
    let mut moves: Vec<EquipmentSlotMove<'a>> = Vec::new();

    for ItemPlaceChange { section, read, place } in changes {
      if !sprites
        .iter()
        .any(|sprite| sprite.section == *section && sprite.cells == *read)
      {
        return Err(XrfError::invalid(format!(
          "'{section}' does not lie where it was read on the sheet"
        )));
      }

      match moves.iter().find(|it| it.from == *read) {
        Some(other) if other.to != *place => {
          return Err(XrfError::invalid(format!(
            "'{section}' and '{}' share a slot, which moves as one",
            other.section
          )));
        }
        Some(_) => {}
        None => moves.push(EquipmentSlotMove {
          section,
          from: *read,
          to: *place,
        }),
      }
    }

    let mut kept: Vec<&'a EquipmentSprite> = Vec::new();

    for sprite in sprites {
      if let Some(slot) = moves.iter().find(|it| it.from == sprite.cells) {
        if !changes.iter().any(|it| it.section == sprite.section) {
          return Err(XrfError::invalid(format!(
            "'{}' shares the slot of '{}', which moves as one",
            sprite.section, slot.section
          )));
        }
      } else if !kept.iter().any(|it| it.cells == sprite.cells) {
        kept.push(sprite);
      }
    }

    let moved: Self = Self { kept, moves };

    moved.require_laid(columns, rows)?;

    Ok(moved)
  }

  /// Whether no slot moves.
  pub fn is_empty(&self) -> bool {
    self.moves.is_empty()
  }

  /// `sheet` with the entries of the slots moved in their new cells.
  pub fn apply(&self, sheet: &EquipmentSheet) -> EquipmentSheet {
    EquipmentSheet {
      entries: sheet
        .entries
        .iter()
        .map(
          |entry| match self.moves.iter().find(|it| it.from == entry.picture.cells) {
            Some(slot) => {
              let mut moved: EquipmentSheetEntry = entry.clone();

              moved.picture.cells = slot.to;
              moved
            }
            None => entry.clone(),
          },
        )
        .collect(),
      ..sheet.clone()
    }
  }

  /// How a picture of the sheet whose cells span `density` pixels is painted anew: every slot moved cleared where it
  /// was, every slot left in place over what that cleared shown again, then every slot moved shown where it goes.
  pub fn list_patches(&self, density: u32) -> Vec<DdsBasePatch> {
    let cleared: Vec<DdsBasePatch> = self
      .moves
      .iter()
      .map(|slot| DdsBasePatch::Cleared {
        rect: slot.from.scaled(density),
      })
      .collect();
    let shown = |from: Rect<u32>, to: Rect<u32>| {
      let to: Rect<u32> = to.scaled(density);

      DdsBasePatch::Moved {
        from: from.scaled(density),
        x: to.x,
        y: to.y,
      }
    };
    let kept = self
      .kept
      .iter()
      .filter(|sprite| {
        self
          .moves
          .iter()
          .any(|slot| slot.from.intersect(&sprite.cells).is_some())
      })
      .map(|sprite| shown(sprite.cells, sprite.cells));

    cleared
      .iter()
      .copied()
      .chain(kept)
      .chain(self.moves.iter().map(|slot| shown(slot.from, slot.to)))
      .collect()
  }

  /// `texture`, a sheet whose cells span `density` pixels, with its slots moved as the file `path` names it: a `.dds`
  /// keeping every block no move touches, a `.png` as the picture it decodes to.
  ///
  /// # Errors
  ///
  /// Returns an error when `path` names another kind of file ([`EquipmentSheet::require_format`]), and where
  /// [`DdsFile::patch_base`] or the decoder fails.
  pub fn encode_texture(&self, texture: &DdsFile, density: u32, path: &Path) -> XrfResult<Vec<u8>> {
    EquipmentSheet::require_format(path)?;

    let patches: Vec<DdsBasePatch> = self.list_patches(density);

    if XrayExtension::Dds.matches_path(path) {
      return texture.patch_base(&patches)?.write_to_bytes();
    }

    let image: RgbaImage = DdsBasePatch::paint(&texture.decode_rgba(0)?, &patches)?;

    Ok(DdsPng::encode(&image)?.bytes)
  }

  /// Requires every slot moved to lie on the sheet and over no other, as every other lies once all have moved.
  fn require_laid(&self, columns: u32, rows: u32) -> XrfResult {
    for slot in &self.moves {
      if !slot.to.is_within(columns, rows) {
        return Err(XrfError::invalid(format!("'{}' would lie off the sheet", slot.section)));
      }

      let kept: Option<&str> = self
        .kept
        .iter()
        .find(|sprite| sprite.cells.intersect(&slot.to).is_some())
        .map(|sprite| sprite.section.as_str());
      let moved: Option<&str> = self
        .moves
        .iter()
        .find(|other| other.from != slot.from && other.to.intersect(&slot.to).is_some())
        .map(|other| other.section);

      if let Some(section) = kept.or(moved) {
        return Err(XrfError::invalid(format!(
          "'{}' would lie over '{section}'",
          slot.section
        )));
      }
    }

    Ok(())
  }
}
