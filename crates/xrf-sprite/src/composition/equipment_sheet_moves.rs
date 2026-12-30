use std::path::Path;

use xrf_dds::{DdsBasePatch, DdsFile, DdsMetadata};
use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_image::{PngFile, RgbaImage};
use xrf_item::ItemPlaceChange;
use xrf_math::Rect;

use crate::composition::{EquipmentItemPicture, EquipmentSheet, EquipmentSheetSize};
use crate::equipment::EquipmentSprite;

/// Move of items of one slot to the same cells, named by the first of them.
#[derive(Clone, Debug)]
struct EquipmentSlotMove<'a> {
  section: &'a str,
  from: Rect<u32>,
  to: Rect<u32>,
}

/// Moves of a sheet's items to other cells, made at once.
///
/// A moved item takes a copy of its slot's picture, so nothing is drawn again, and items of one slot may go to the same
/// cells. A slot every item left becomes empty, except where a remaining slot overlaps it. No item may land off the
/// sheet or over another slot, its old one included.
///
/// The sheet may grow or shrink from its top left, as long as every remaining slot fits. Pictures given to items are
/// painted last.
pub struct EquipmentSheetMoves<'a> {
  /// First remaining item of every slot that keeps one.
  kept: Vec<&'a EquipmentSprite>,
  /// Cells of every slot that all of its items left.
  vacated: Vec<Rect<u32>>,
  moves: Vec<EquipmentSlotMove<'a>>,
  /// Size of the sheet after the moves.
  size: EquipmentSheetSize,
  /// Every item where it lies after the moves.
  laid: Vec<EquipmentSprite>,
  /// Pictures given to items, painted last.
  pictures: Vec<EquipmentItemPicture>,
}

impl<'a> EquipmentSheetMoves<'a> {
  /// Creates the moves `changes` make among `sprites`, on a sheet of `size` after them.
  ///
  /// # Errors
  ///
  /// Returns an error naming the item when it does not lie where the change read it, or when it would lie off the sheet
  /// or over another slot.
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

  /// Returns the moves with `pictures` painted over their items, wherever those lie.
  #[must_use]
  pub fn with_pictures(self, pictures: Vec<EquipmentItemPicture>) -> Self {
    Self { pictures, ..self }
  }

  /// Returns whether no slot moves.
  pub fn is_empty(&self) -> bool {
    self.moves.is_empty()
  }

  /// Returns the patches that make the moves on a sheet whose cells span `density` pixels.
  ///
  /// In order, they clear every slot all items left, show again the remaining slots that this clearing touched, copy
  /// the moved slots to their new cells, and paint the pictures given to items.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`EquipmentItemPicture::list_patches`].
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

  /// Encodes `texture`, a sheet whose cells span `density` pixels, with the moves and the new size, as the file `path`
  /// names.
  ///
  /// A `.dds` keeps every block that no move or new size touches; a `.png` is the decoded picture.
  ///
  /// # Errors
  ///
  /// Returns an error when [`EquipmentSheet::require_format`] refuses `path`, or [`DdsFile::patch_base`] or the decoder
  /// fails.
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

    Ok(PngFile::encode(&image)?.bytes)
  }

  /// Requires every item to lie on the sheet after the moves, and no moved one to lie over another slot.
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
