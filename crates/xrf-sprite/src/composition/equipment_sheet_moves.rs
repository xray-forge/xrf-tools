use std::path::Path;

use image::RgbaImage;
use xrf_dds::{DdsBasePatch, DdsFile, DdsMetadata, DdsPng};
use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_item::ItemPlaceChange;
use xrf_math::Rect;

use crate::composition::{EquipmentItemPicture, EquipmentSheet, EquipmentSheetSize};
use crate::equipment::EquipmentSprite;

/// Items of one slot carried to the same other cells, and the first of them, which names them.
#[derive(Clone, Debug)]
struct EquipmentSlotMove<'a> {
  section: &'a str,
  from: Rect<u32>,
  to: Rect<u32>,
}

/// Slots of a sheet carried to other cells at once, as items laid elsewhere say: a slot's items go together, or some
/// leave it alone or to places of their own while the rest stay; items laid where they are read stay. Nothing lands off
/// the sheet or over another slot, the one left included, but items of one slot may go to the same cells. What goes
/// carries the slot's picture, so nothing is drawn again: a slot every item left is empty sheet, but where a slot left
/// in place still covers it, and one some stay in keeps its picture as those leaving take a copy. The sheet may grow or
/// shrink from its top left as it does; no slot that stays may lie off it. Pictures given to items are painted last,
/// over wherever their items lie.
pub struct EquipmentSheetMoves<'a> {
  /// Every slot some item stays in, by the first item of it.
  kept: Vec<&'a EquipmentSprite>,
  /// The cells of every slot each item of it left.
  vacated: Vec<Rect<u32>>,
  moves: Vec<EquipmentSlotMove<'a>>,
  /// The sheet's cells once the slots have moved.
  size: EquipmentSheetSize,
  /// Every item, where it lies once the slots have moved.
  laid: Vec<EquipmentSprite>,
  /// Pictures given to items, painted last over wherever those lie.
  pictures: Vec<EquipmentItemPicture>,
}

impl<'a> EquipmentSheetMoves<'a> {
  /// The moves `changes` make of the slots of `sprites` on a sheet of `size` once they are made.
  ///
  /// # Errors
  ///
  /// Returns an error naming the item when it lies on no slot or not where it was read, and when items would lie off
  /// the sheet or over another slot.
  pub fn new(
    sprites: &'a [EquipmentSprite],
    changes: &'a [ItemPlaceChange],
    size: EquipmentSheetSize,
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

      if read != place && !moves.iter().any(|it| it.from == *read && it.to == *place) {
        moves.push(EquipmentSlotMove {
          section,
          from: *read,
          to: *place,
        });
      }
    }

    let mut kept: Vec<&'a EquipmentSprite> = Vec::new();

    for sprite in sprites {
      let is_moved: bool = changes
        .iter()
        .any(|it| it.section == sprite.section && it.read != it.place);

      if !is_moved && !kept.iter().any(|it| it.cells == sprite.cells) {
        kept.push(sprite);
      }
    }

    let mut vacated: Vec<Rect<u32>> = Vec::new();

    for slot in &moves {
      if !kept.iter().any(|it| it.cells == slot.from) && !vacated.contains(&slot.from) {
        vacated.push(slot.from);
      }
    }

    let laid: Vec<EquipmentSprite> = EquipmentSprite::new_list_laid(sprites, changes);
    let moved: Self = Self {
      kept,
      vacated,
      moves,
      size,
      laid,
      pictures: Vec::new(),
    };

    moved.require_laid()?;

    Ok(moved)
  }

  /// The same moves, with `pictures` painted over the items they are given to wherever those lie.
  #[must_use]
  pub fn with_pictures(self, pictures: Vec<EquipmentItemPicture>) -> Self {
    Self { pictures, ..self }
  }

  /// Whether no slot moves.
  pub fn is_empty(&self) -> bool {
    self.moves.is_empty()
  }

  /// How a picture of the sheet whose cells span `density` pixels is painted anew: every slot left by all its items
  /// cleared, every slot left in place over what that cleared shown again, every slot's items moved shown where they
  /// go, then every picture given over its item.
  ///
  /// # Errors
  ///
  /// As [`EquipmentItemPicture::list_patches`].
  pub fn list_patches(&self, density: u32) -> XrfResult<Vec<DdsBasePatch>> {
    let cleared: Vec<DdsBasePatch> = self
      .vacated
      .iter()
      .map(|cells| DdsBasePatch::Cleared {
        rect: cells.scaled(density),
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
          .vacated
          .iter()
          .any(|cells| cells.intersect(&sprite.cells).is_some())
      })
      .map(|sprite| shown(sprite.cells, sprite.cells));

    Ok(
      cleared
        .into_iter()
        .chain(kept)
        .chain(self.moves.iter().map(|slot| shown(slot.from, slot.to)))
        .chain(EquipmentItemPicture::list_patches(&self.pictures, &self.laid, density)?)
        .collect(),
    )
  }

  /// `texture`, a sheet whose cells span `density` pixels, with its slots moved and its size made as the file `path`
  /// names it: a `.dds` keeping every block no move or new size touches, a `.png` as the picture it decodes to.
  ///
  /// # Errors
  ///
  /// Returns an error when `path` names another kind of file ([`EquipmentSheet::require_format`]), and where
  /// [`DdsFile::patch_base`] or the decoder fails.
  pub fn encode_texture(&self, texture: &DdsFile, density: u32, path: &Path) -> XrfResult<Vec<u8>> {
    EquipmentSheet::require_format(path)?;

    let patches: Vec<DdsBasePatch> = self.list_patches(density)?;
    let metadata: DdsMetadata = texture.metadata();
    let width: u32 = self.size.get_width(density, metadata.width);
    let height: u32 = self.size.get_height(density, metadata.height);

    if XrayExtension::Dds.matches_path(path) {
      return texture.patch_base_sized(width, height, &patches)?.write_to_bytes();
    }

    let image: RgbaImage = DdsBasePatch::paint_sized(&texture.decode_rgba(0)?, width, height, &patches)?;

    Ok(DdsPng::encode(&image)?.bytes)
  }

  /// Requires every item to lie on the sheet once all have moved, and every one moved over no other slot.
  fn require_laid(&self) -> XrfResult {
    let EquipmentSheetSize { columns, rows } = self.size;

    if let Some(sprite) = self.kept.iter().find(|sprite| !sprite.cells.is_within(columns, rows)) {
      return Err(XrfError::invalid(format!(
        "'{}' would lie off the sheet",
        sprite.section
      )));
    }

    for (index, slot) in self.moves.iter().enumerate() {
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
        .enumerate()
        .find(|(other, it)| *other != index && it.to.intersect(&slot.to).is_some())
        .map(|(_, it)| it.section);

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
