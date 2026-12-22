use std::sync::Arc;

use bytes::Bytes;
use xrf_dds::{DdsFile, DdsPng};
use xrf_dltx::DltxDialect;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::{AssetMountState, AssetSource};
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::{SessionId, SessionSnapshot};
use xrf_error::XrfResult;
use xrf_item::ItemIconSheet;
use xrf_ltx::Ltx;
use xrf_ltx_project::{LtxProject, LtxProjectOptions};
use xrf_sprite::{EquipmentSheetSize, EquipmentSprite};
use xrf_vfs::{XrayAsset, XrayAssetType, XrayInputRecord, XrayLogicalPath, XraySearch};

use crate::sprite::{
  EquipmentSheetLocation, EquipmentSheetSource, EquipmentSpriteDocuments, EquipmentSpriteMetadata, EquipmentSpriteOpen,
};

/// What a configuration says of a sheet.
#[derive(Default)]
struct EquipmentSheetContent {
  layout: ItemIconSheet,
  sprites: Vec<EquipmentSprite>,
}

/// One opened sheet: what the editor is told about it, and the picture it is drawn from.
pub struct EquipmentSpriteDocument {
  pub metadata: EquipmentSpriteMetadata,
  /// The sheet as a PNG, served to the page as it is held.
  pub preview: Bytes,
  /// What finding and reading the sheet in its roots answered, which a write over it expects still to hold: empty for a
  /// file opened by its path.
  pub record: XrayInputRecord,
}

impl EquipmentSpriteDocument {
  /// Reads every part before any of it can become the opened sprite, the sheet and its configuration through one fresh
  /// search of the roots where either lies in them.
  ///
  /// # Errors
  ///
  /// Returns an error where the roots cannot be searched or the sheet cannot be read or decoded; a configuration that
  /// cannot be read is kept as the document's `config_error` instead.
  pub fn read(assets: &AssetMountState, open: EquipmentSpriteOpen) -> TauriResult<Self> {
    let search: Option<XraySearch> = open
      .reads_roots()
      .then(|| assets.search_fresh(&open.roots))
      .transpose()?;
    let record: XrayInputRecord = XrayInputRecord::new();
    let (preview, location): (DdsPng, EquipmentSheetLocation) = Self::read_sheet(
      search.clone().map(|search| search.with_recording(&record)).as_ref(),
      &open.sheet,
    )?;
    let (content, config_error): (EquipmentSheetContent, Option<String>) =
      match Self::read_content(search.as_ref(), &open) {
        Ok(content) => (content, None),
        Err(error) => (EquipmentSheetContent::default(), Some(error)),
      };

    Ok(Self {
      metadata: EquipmentSpriteMetadata {
        can_compose: open.require_items().is_ok(),
        open,
        location,
        config_error,
        sprites: content.sprites,
        cell_size: content.layout.cell_size,
        size: EquipmentSheetSize::of_pixels(preview.width, preview.height, content.layout.cell_size),
      },
      preview: Bytes::from(preview.bytes),
      record,
    })
  }

  /// Reads the sheet `previous` holds again, as it was asked for, into the new handle `id` on the pool; a read that
  /// fails gives the new handle up and leaves `previous` as it was.
  ///
  /// # Errors
  ///
  /// Returns an error where `previous` holds nothing, `id` cannot be reserved, or the sheet cannot be read again.
  pub async fn reload(
    documents: &EquipmentSpriteDocuments,
    execution: &ExecutionState,
    assets: &AssetMountState,
    id: SessionId,
    previous: SessionId,
  ) -> TauriResult<Arc<SessionSnapshot<Self>>> {
    let assets: AssetMountState = AssetMountState::clone(assets);

    documents
      .reload_on_pool(execution, id, previous, "Reloading an equipment sheet", move |held| {
        log::info!("Reloading equipment sheet: {}", held.metadata.open.sheet.label());

        Self::read(&assets, held.metadata.open.clone())
      })
      .await
  }

  /// Decodes the sheet and works out where it came from.
  fn read_sheet(
    search: Option<&XraySearch>,
    source: &EquipmentSheetSource,
  ) -> TauriResult<(DdsPng, EquipmentSheetLocation)> {
    match source {
      EquipmentSheetSource::File { path } => Ok((
        Self::decode_preview(DdsFile::read_from_path(path))?,
        EquipmentSheetLocation::of_file(path),
      )),
      EquipmentSheetSource::Asset { reference } => Self::read_located_sheet(Self::require(search)?, reference),
    }
  }

  /// Decodes the sheet a reference resolves to in the mounted roots.
  fn read_located_sheet(search: &XraySearch, reference: &str) -> TauriResult<(DdsPng, EquipmentSheetLocation)> {
    let asset: XrayAsset = Self::locate_sheet(search, reference)?;
    let preview: DdsPng = Self::decode_preview(search.read_asset(&asset).and_then(DdsFile::read_from_vec))?;

    Ok((preview, EquipmentSheetLocation::of_asset(asset)))
  }

  /// The sheet a reference resolves to in the roots `search` reads.
  ///
  /// # Errors
  ///
  /// Returns an error when it resolves to nothing there.
  pub(crate) fn locate_sheet(search: &XraySearch, reference: &str) -> TauriResult<XrayAsset> {
    search
      .resolve(XrayAssetType::Dds, reference)
      .map_err(|error| format!("Rejected equipment sheet '{reference}': {error}"))?
      .get_asset()
      .cloned()
      .ok_or_else(|| format!("Equipment sheet '{reference}' resolves to nothing in the mounted roots"))
  }

  /// Decodes whatever the sheet turned out to be.
  fn decode_preview(read: XrfResult<DdsFile>) -> TauriResult<DdsPng> {
    read.and_then(|dds| dds.to_png()).map_err(String::from)
  }

  /// Reads the configuration: how it lays the sheet out, and what it puts there.
  fn read_content(search: Option<&XraySearch>, open: &EquipmentSpriteOpen) -> Result<EquipmentSheetContent, String> {
    let Some(config) = open.config.as_ref() else {
      return Ok(EquipmentSheetContent::default());
    };

    Self::read_config(search, open, config)
      .and_then(|ltx| {
        Ok(EquipmentSheetContent {
          layout: ItemIconSheet::read(&ltx)?,
          sprites: EquipmentSprite::new_list_from_ltx(&ltx),
        })
      })
      .map_err(|error| format!("Could not read '{}': {error}", config.label()))
  }

  /// Resolves one configuration: a file from its own directory, an entry point through the roots' search, so it reads
  /// the same snapshot as the sheet.
  fn read_config(search: Option<&XraySearch>, open: &EquipmentSpriteOpen, config: &AssetSource) -> TauriResult<Ltx> {
    match config {
      AssetSource::File { path } => {
        Ltx::read_from_file_with_dialect(path, DltxDialect::select(open.is_dltx).as_ref()).map_err(String::from)
      }
      AssetSource::Asset { logical_path } => {
        let options: LtxProjectOptions = LtxProjectOptions::default().with_dialect(DltxDialect::select(open.is_dltx));
        let project: LtxProject =
          LtxProject::open_at_search_opt(open.roots.describe(), Self::require(search)?, None, options)?;
        let entry: XrayLogicalPath = XrayLogicalPath::new(logical_path)?;

        project
          .read_resolution(&entry)
          .map(|resolution| resolution.ltx.clone())
          .map_err(String::from)
      }
    }
  }

  fn require(search: Option<&XraySearch>) -> TauriResult<&XraySearch> {
    search.ok_or_else(|| String::from("The equipment sheet's roots were not searched"))
  }
}
