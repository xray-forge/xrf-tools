use std::sync::Arc;

use bytes::Bytes;
use xrf_dds::DdsFile;
use xrf_dltx::DltxDialect;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::{AssetMountState, AssetSource};
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::{SessionId, SessionSnapshot};
use xrf_error::XrfResult;
use xrf_image::PngFile;
use xrf_item::ItemIconSheet;
use xrf_ltx::Ltx;
use xrf_ltx_project::{LtxProject, LtxProjectOptions};
use xrf_sprite::{EquipmentSheetSize, EquipmentSprite};
use xrf_vfs::{XrayAsset, XrayAssetType, XrayInputRecord, XrayLogicalPath, XraySearch};

use crate::sprite::{
  EquipmentSheetLocation, EquipmentSheetSource, EquipmentSpriteDocuments, EquipmentSpriteMetadata, EquipmentSpriteOpen,
};

/// Layout and items a configuration declares for a sheet.
#[derive(Default)]
struct EquipmentSheetContent {
  layout: ItemIconSheet,
  sprites: Vec<EquipmentSprite>,
}

/// Opened sheet with its metadata and picture.
pub struct EquipmentSpriteDocument {
  pub metadata: EquipmentSpriteMetadata,
  /// The sheet as a PNG for the page.
  pub preview: Bytes,
  /// Record of the files read to find and load the sheet, which a write checks for changes; empty for a file opened by
  /// its path.
  pub record: XrayInputRecord,
}

impl EquipmentSpriteDocument {
  /// Reads the sheet and its configuration through one fresh search of the roots, when either lies in them.
  ///
  /// A configuration that cannot be read is reported in `config_error` and does not fail the opening.
  ///
  /// # Errors
  ///
  /// Returns an error when the roots cannot be searched, or the sheet cannot be read or decoded.
  pub fn read(assets: &AssetMountState, open: EquipmentSpriteOpen) -> TauriResult<Self> {
    let search: Option<XraySearch> = open
      .reads_roots()
      .then(|| assets.search_fresh(&open.roots))
      .transpose()?;
    let record: XrayInputRecord = XrayInputRecord::new();
    let (preview, location): (PngFile, EquipmentSheetLocation) = Self::read_sheet(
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

  /// Reads the sheet of `previous` again on the pool, with its original request, into the new handle `id`.
  ///
  /// A failed read releases `id` and leaves `previous` unchanged.
  ///
  /// # Errors
  ///
  /// Returns an error when `previous` is not open, `id` cannot be reserved, or the sheet cannot be read.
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

  /// Decodes the sheet and locates it.
  fn read_sheet(
    search: Option<&XraySearch>,
    source: &EquipmentSheetSource,
  ) -> TauriResult<(PngFile, EquipmentSheetLocation)> {
    match source {
      EquipmentSheetSource::File { path } => Ok((
        Self::decode_preview(DdsFile::read_from_path(path))?,
        EquipmentSheetLocation::of_file(path),
      )),
      EquipmentSheetSource::Asset { reference } => Self::read_located_sheet(Self::require(search)?, reference),
    }
  }

  /// Finds a sheet by its reference in the roots and decodes it.
  fn read_located_sheet(search: &XraySearch, reference: &str) -> TauriResult<(PngFile, EquipmentSheetLocation)> {
    let asset: XrayAsset = Self::locate_sheet(search, reference)?;
    let preview: PngFile = Self::decode_preview(search.read_asset(&asset).and_then(DdsFile::read_from_vec))?;

    Ok((preview, EquipmentSheetLocation::of_asset(asset)))
  }

  /// Finds a sheet by its reference in the roots.
  ///
  /// # Errors
  ///
  /// Returns an error when the reference is invalid or no root has the sheet.
  pub(crate) fn locate_sheet(search: &XraySearch, reference: &str) -> TauriResult<XrayAsset> {
    search
      .resolve(XrayAssetType::Dds, reference)
      .map_err(|error| format!("Rejected equipment sheet '{reference}': {error}"))?
      .get_asset()
      .cloned()
      .ok_or_else(|| format!("Equipment sheet '{reference}' resolves to nothing in the mounted roots"))
  }

  /// Converts the read sheet to a PNG.
  fn decode_preview(read: XrfResult<DdsFile>) -> TauriResult<PngFile> {
    read.and_then(|dds| dds.to_png()).map_err(String::from)
  }

  /// Reads the sheet's layout and items from the configuration.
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

  /// Resolves a configuration: a file from its own directory, or an entry point through the search that read the sheet.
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
