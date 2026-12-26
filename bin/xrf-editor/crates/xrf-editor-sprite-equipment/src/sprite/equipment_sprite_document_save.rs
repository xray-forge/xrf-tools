use std::path::{Path, PathBuf};

use xrf_dds::{DdsFile, DdsMetadata};
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::{AssetMountState, AssetWrites};
use xrf_error::XrfResult;
use xrf_fs::HostFileIdentity;
use xrf_icon_renderer::{ItemRenderEdit, ItemTree};
use xrf_item::{ItemIconSheet, ItemPlaceEdit};
use xrf_ltx_project::LtxTreeEditor;
use xrf_sprite::{EquipmentItemPicture, EquipmentSheetMoves, EquipmentSheetSize, EquipmentSlotEdits, EquipmentSprite};
use xrf_vfs::{XrayAsset, XrayInputRecord, XrayLogicalPath, XrayMount, XraySearch, XraySourceKind, XrayTransaction};

use crate::draft::EquipmentSheetDraft;
use crate::items::{EquipmentItemsRead, EquipmentItemsSaved};
use crate::request::{SpriteEquipmentSaveAsRequest, SpriteEquipmentSaveRequest};
use crate::sprite::{EquipmentSheetSource, EquipmentSpriteDocument, EquipmentSpriteOpen};

/// Source of a written sheet's pictures: a draft, or the open sheet's texture.
enum EquipmentSheetPictures<'a> {
  Made(&'a EquipmentSheetDraft),
  Texture { texture: Box<DdsFile>, cell_size: u32 },
}

impl EquipmentSheetPictures<'_> {
  /// Encodes the sheet in the format of `path`, with the layout of `edits` and `pictures` painted over their items.
  ///
  /// All items of the open sheet are passed in `sprites`, in the cells their configs give them.
  fn encode(
    &self,
    sprites: &[EquipmentSprite],
    edits: &EquipmentSlotEdits,
    pictures: Vec<EquipmentItemPicture>,
    path: &Path,
  ) -> XrfResult<Vec<u8>> {
    match self {
      Self::Made(draft) => draft.encode(sprites, edits, &pictures, path),
      Self::Texture { texture, cell_size } => {
        let metadata: DdsMetadata = texture.metadata();
        let size: EquipmentSheetSize = edits
          .size
          .unwrap_or_else(|| EquipmentSheetSize::of_pixels(metadata.width, metadata.height, *cell_size));

        EquipmentSheetMoves::new(sprites, &edits.places, size)?
          .with_pictures(pictures)
          .encode_texture(texture, *cell_size, path)
      }
    }
  }
}

/// Writing an edited sheet over itself and its items' configs, or to another file.
impl EquipmentSpriteDocument {
  /// Saves the edited sheet and its items' configs in one commit, then reads the requested items again.
  ///
  /// The sheet is written only when `draft` is given, slots move, its size changes or `pictures` are pasted. Moved
  /// slots carry their pictures, and a texture keeps every block that no move or picture touches. An item that cannot
  /// be read after the commit fails alone.
  ///
  /// The save is refused when a file to write is archived, the sheet changed since it was opened, or a config changed
  /// since this call read it.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`LtxTreeEditor::new`], which refuses configs read under DLTX, [`ItemRenderEdit::apply`],
  /// [`ItemPlaceEdit::apply`] and [`EquipmentSheetMoves::new`], and an error when the commit is refused.
  pub(crate) fn save(
    &self,
    assets: &AssetMountState,
    request: &SpriteEquipmentSaveRequest,
    draft: Option<&EquipmentSheetDraft>,
    pictures: Vec<EquipmentItemPicture>,
  ) -> TauriResult<EquipmentItemsSaved> {
    let open: &EquipmentSpriteOpen = &self.metadata.open;
    let edits: &EquipmentSlotEdits = &request.edits;
    let is_sheet_written: bool =
      draft.is_some() || !edits.places.is_empty() || edits.size.is_some() || !pictures.is_empty();
    let record: XrayInputRecord = XrayInputRecord::new();

    if is_sheet_written {
      record.extend_from(&self.record);
    }

    assets.search_fresh(&open.roots)?;

    let tree: ItemTree = open.read_items_recording(assets, &record)?;
    let search: &XraySearch = tree.files.get_search();
    let mut editor: LtxTreeEditor<'_> = LtxTreeEditor::new(&tree.configs, search)?;

    ItemRenderEdit::new(&tree).apply(&mut editor, &request.renders)?;
    ItemPlaceEdit::apply(&mut editor, &edits.places)?;

    let mut files: Vec<XrayLogicalPath> = editor.list_files().cloned().collect();
    let mut transaction: XrayTransaction = editor.into_transaction()?;

    if is_sheet_written {
      let asset: XrayAsset = self.locate_texture(search)?;
      let path: &XrayLogicalPath = asset.get_logical_path();
      let sprites: Vec<EquipmentSprite> = EquipmentSprite::new_list_from_ltx(&tree.configs.ltx);
      let source: EquipmentSheetPictures<'_> = match draft {
        Some(draft) => EquipmentSheetPictures::Made(draft),
        None => EquipmentSheetPictures::Texture {
          texture: Box::new(DdsFile::read_from_vec(search.read_asset(&asset)?)?),
          cell_size: ItemIconSheet::read(&tree.configs.ltx)?.cell_size,
        },
      };
      let bytes: Vec<u8> = source.encode(&sprites, edits, pictures, Path::new(path.as_str()))?;

      transaction = transaction.with_write(path.as_str(), bytes)?;
      files.push(path.clone());
    }

    assets.commit(&transaction)?;

    Ok(EquipmentItemsSaved {
      files,
      read: EquipmentItemsRead::read_or_fail(&open.read_items(assets), &request.sections),
    })
  }

  /// Writes the edited sheet to another file, with the pictures of `draft` or its own and `pictures` painted over their
  /// items.
  ///
  /// The open sheet and the configs stay unchanged. The save is refused when the sheet changed since it was opened,
  /// since its slots could carry pictures the user has not seen. It is also refused when the roots read the file as
  /// this sheet, which would then contradict its configs.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`EquipmentSheetMoves::new`] and [`EquipmentSheetMoves::encode_texture`], and an error when
  /// the file is read as the sheet or cannot be written.
  pub(crate) fn save_as(
    &self,
    assets: &AssetMountState,
    request: &SpriteEquipmentSaveAsRequest,
    draft: Option<&EquipmentSheetDraft>,
    pictures: Vec<EquipmentItemPicture>,
  ) -> TauriResult {
    if self.is_read_as_sheet(assets, &request.path)? {
      return Err(format!(
        "'{}' is read as the open sheet. Use Save to write over the open sheet",
        request.path.display()
      ));
    }

    let record: XrayInputRecord = XrayInputRecord::new();
    let sprites: &[EquipmentSprite] = &self.metadata.sprites;

    record.extend_from(&self.record);

    let source: EquipmentSheetPictures<'_> = match draft {
      Some(draft) => EquipmentSheetPictures::Made(draft),
      None => EquipmentSheetPictures::Texture {
        texture: Box::new(self.read_texture(assets, &record)?),
        cell_size: self.metadata.cell_size,
      },
    };
    let bytes: Vec<u8> = source.encode(sprites, &request.edits, pictures, &request.path)?;
    let mut writes: AssetWrites = AssetWrites::default();

    writes.stage_bytes(&request.path, &bytes)?;
    writes.publish(assets, Some(&record))?;

    Ok(())
  }

  /// Reads the sheet's current texture, recording a read through the roots into `record`.
  fn read_texture(&self, assets: &AssetMountState, record: &XrayInputRecord) -> TauriResult<DdsFile> {
    match &self.metadata.open.sheet {
      EquipmentSheetSource::File { path } => Ok(DdsFile::read_from_path(path)?),
      EquipmentSheetSource::Asset { .. } => {
        let search: XraySearch = assets.search_fresh(&self.metadata.open.roots)?.with_recording(record);

        Ok(DdsFile::read_from_vec(
          search.read_asset(&self.locate_texture(&search)?)?,
        )?)
      }
    }
  }

  /// Returns whether the sheet is or could be read from `file`.
  ///
  /// That is the file it was opened from, or its logical path in any loose root, even when no file exists there or
  /// another root takes precedence. [`HostFileIdentity::is_same_file`] compares them, so another spelling of the path
  /// matches too.
  fn is_read_as_sheet(&self, assets: &AssetMountState, file: &Path) -> TauriResult<bool> {
    let open: &EquipmentSpriteOpen = &self.metadata.open;
    let reference: &str = match &open.sheet {
      EquipmentSheetSource::File { path } => return Ok(HostFileIdentity::is_same_file(Path::new(path), file)?),
      EquipmentSheetSource::Asset { reference } => reference,
    };
    let search: XraySearch = assets.search_fresh(&open.roots)?;
    let sheet: XrayLogicalPath = Self::locate_sheet(&search, reference)?.get_logical_path().clone();

    for source in search.list_sources() {
      let mount: &XrayMount = source.mount;
      let base: &str = mount.get_base();

      if mount.get_kind() != XraySourceKind::Directory {
        continue;
      }

      let relative: Option<&str> = if base.is_empty() {
        Some(sheet.as_str())
      } else {
        sheet.strip_prefix(base)?
      };

      if let Some(relative) = relative {
        let held: PathBuf = mount
          .get_source()
          .get_root_path()
          .join(XrayLogicalPath::new(relative)?.to_host_relative_path());

        if HostFileIdentity::is_same_file(&held, file)? {
          return Ok(true);
        }
      }
    }

    Ok(false)
  }

  /// Finds the sheet in the roots, failing for one opened by its path.
  fn locate_texture(&self, search: &XraySearch) -> TauriResult<XrayAsset> {
    match &self.metadata.open.sheet {
      EquipmentSheetSource::Asset { reference } => Self::locate_sheet(search, reference),
      EquipmentSheetSource::File { path } => Err(format!("'{path}' is not in the roots")),
    }
  }
}
