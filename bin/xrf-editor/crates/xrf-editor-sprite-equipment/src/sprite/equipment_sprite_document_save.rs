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

/// Where a written sheet's pictures come from: a new sheet made from the items, or the open sheet's texture.
enum EquipmentSheetPictures<'a> {
  Made(&'a EquipmentSheetDraft),
  Texture { texture: Box<DdsFile>, cell_size: u32 },
}

impl EquipmentSheetPictures<'_> {
  /// The sheet with its items and its cells as `edits` lay them and `pictures` painted over the items given them, as
  /// the file `path` names it, a `.dds` or a `.png`; `sprites` are every item of the open sheet as its configs lay
  /// them.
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

/// Writing an open sheet as it is edited: over itself and the configs of its items, or to a file of its own.
impl EquipmentSpriteDocument {
  /// Writes how items are drawn and where they lie into the configs of the trees as their files stand on disk, and the
  /// sheet where its pictures come from `draft`, slots move, its grid changes or `pictures` are pasted, all or none;
  /// then answers the files written and the items asked for as the files say once they are. Moved slots carry their
  /// pictures: a texture keeps every block no move or picture touches. Refused where a file to write is archived, or
  /// moves under the save: the sheet since it was opened, a config since this read it. An item that cannot be read
  /// after fails alone, as what was written stays written.
  ///
  /// # Errors
  ///
  /// As [`ItemRenderEdit::apply`], [`ItemPlaceEdit::apply`] and [`EquipmentSheetMoves::new`], and an error under DLTX:
  /// which patch file should win is not the editor's to guess.
  pub(crate) fn save(
    &self,
    assets: &AssetMountState,
    request: &SpriteEquipmentSaveRequest,
    draft: Option<&EquipmentSheetDraft>,
    pictures: Vec<EquipmentItemPicture>,
  ) -> TauriResult<EquipmentItemsSaved> {
    let open: &EquipmentSpriteOpen = &self.metadata.open;

    if open.is_dltx {
      return Err(String::from(
        "The configs are patched by DLTX files, where saving an item is not supported",
      ));
    }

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
    let mut editor: LtxTreeEditor<'_> = LtxTreeEditor::new(&tree.configs, search);

    ItemRenderEdit::new(&tree).apply(&mut editor, &request.renders)?;
    ItemPlaceEdit::new(&tree.configs).apply(&mut editor, &edits.places)?;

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

  /// Writes the sheet as it is edited to a file of its own: its pictures from `draft` or its own, its slots where the
  /// request lays them, `pictures` painted over the items given them. The open sheet and the configs stay as they are.
  /// Refused where the open sheet moved since it was opened, as its slots would carry pictures no one saw, and where
  /// the file is the sheet itself, or one the roots would read as it: the sheet would change under configs that lay it
  /// out otherwise, which is what Save writes together.
  ///
  /// # Errors
  ///
  /// As [`EquipmentSheetMoves::new`] and [`EquipmentSheetMoves::encode_texture`], and an error when the file is read as
  /// the sheet or cannot be written.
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

  /// The sheet's texture as it stands, read through the roots for one found in them, recording into `record` what is
  /// read.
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

  /// Whether the sheet is read from `file`: the file it was opened from, or where a loose source of its roots holds its
  /// logical path, there yet or not, which the game would read once those ahead of it go. Compared as
  /// [`HostFileIdentity::is_same_file`] compares, so another spelling of the same file is caught.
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

  /// Where the roots `search` reads find the sheet.
  fn locate_texture(&self, search: &XraySearch) -> TauriResult<XrayAsset> {
    match &self.metadata.open.sheet {
      EquipmentSheetSource::Asset { reference } => Self::locate_sheet(search, reference),
      EquipmentSheetSource::File { path } => Err(format!("'{path}' is not in the roots")),
    }
  }
}
