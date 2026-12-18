use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use xrf_dds::{DdsFile, DdsMetadata, DdsMipmaps};
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::{AssetMountState, FileStamp};
use xrf_fs::format_path;
use xrf_job::JobHandle;
use xrf_texture::TextureEncodedDescriptor;
use xrf_thm::ThmFormat;
use xrf_units::{BYTES_PER_MEGABYTE, format_bytes};
use xrf_vfs::{XrayAsset, XrayAssetType, XrayRoots, XraySearch};

use crate::describe::{TextureFiles, TextureSource};
use crate::edit::{TextureContentSave, TextureEditTargets, TextureWrite};
use crate::encoding::{
  TextureComparison, TextureContent, TextureEncodingComparison, TexturesCompareRequest, TexturesOpenDocumentRequest,
};

/// One texture the editor has open, held until the editor lets it go: the stored bytes of each reading of its file that
/// was weighed, so a save can write them back after another save replaced them, and the encodes the last weighing
/// made. The page names what it holds by [`TextureContent`], which is how an undo past a save that re-encoded writes
/// the pixels it replaced rather than encoding the encoded ones again.
pub struct TextureDocument {
  /// What to call the texture in a message.
  pub(crate) label: String,
  pub(crate) source: TextureSource,
  pub(crate) roots: XrayRoots,
  /// The texture's two files on disk, or none for one served out of an archive, which has nowhere to be written.
  pub(crate) files: Option<TextureFiles>,
  held: Mutex<TextureDocumentHeld>,
}

/// What a document holds, which weighing changes.
#[derive(Default)]
struct TextureDocumentHeld {
  readings: Vec<TextureReading>,
  comparison: Option<Arc<TextureComparison>>,
}

/// The stored bytes one reading of the texture's file found.
#[derive(Clone)]
struct TextureReading {
  stamp: Option<FileStamp>,
  bytes: Arc<Vec<u8>>,
}

impl TextureDocument {
  /// The most bytes a document holds: the readings it keeps, then the encodes of its last weighing in what they leave.
  /// A 4096 texel square texture with its mip chain is 10.7 MiB in BC1, 21.3 MiB in BC2, BC3 or BC7 and 85.3 MiB
  /// uncompressed, so any reading of it is kept with every encode, 171 MiB with the cut-out BC1. At 8192 texels the
  /// encodes are 683 MiB, and the largest are weighed and not kept; an uncompressed reading, 341 MiB, is not kept
  /// either. Each says so.
  pub const KEPT_BYTES_CAP: u64 = 256 * BYTES_PER_MEGABYTE;

  /// The document of the texture `request` names, its files located as `describe` locates them. Nothing is read until
  /// it is weighed.
  ///
  /// # Errors
  ///
  /// Returns an error when the roots cannot be mounted or the texture resolves to nothing.
  pub(crate) fn open(request: &TexturesOpenDocumentRequest, assets: &AssetMountState) -> TauriResult<Self> {
    let files: Option<TextureFiles> = match &request.source {
      // The texture beside what was named rather than the named file itself: a person opens a texture by picking
      // either half of the pair, and weighing the descriptor's own bytes reads a chunked file as a dds.
      TextureSource::File { .. } => {
        Some(TextureFiles::of(&request.source.to_texture_path().ok_or_else(
          || String::from("A texture outside every root has to be named by a file path"),
        )?))
      }
      TextureSource::Asset { reference } => {
        let search: XraySearch = assets.search(&request.roots)?;
        let descriptor: Option<XrayAsset> = search
          .resolve(XrayAssetType::Thm, reference)
          .ok()
          .and_then(|resolution| resolution.get_asset().cloned());

        TextureEditTargets::locate(&Self::resolve(&search, reference)?, descriptor.as_ref())
      }
    };

    Ok(Self {
      label: request.source.to_label(),
      source: request.source.clone(),
      roots: request.roots.clone(),
      files,
      held: Mutex::default(),
    })
  }

  /// Weighs every candidate against the reading `request.read` names, as kept or as the file holds it now, keeping
  /// that reading's bytes while the cap allows, and the encodes the readings leave room for until the next weighing.
  ///
  /// # Errors
  ///
  /// Returns an error when the file is no longer that reading, cannot be read, or is no texture.
  pub(crate) fn weigh(
    &self,
    job: &JobHandle,
    request: &TexturesCompareRequest,
    mipmaps: DdsMipmaps,
    assets: &AssetMountState,
  ) -> TauriResult<TextureEncodingComparison> {
    let reading: TextureReading = match self.find_reading(request.read) {
      Some(reading) => reading,
      None => self.read_file(assets, request.read)?,
    };
    let is_kept: bool = self.keep(&reading);
    let spare: u64 = Self::KEPT_BYTES_CAP.saturating_sub(self.kept_bytes());
    let comparison: TextureComparison =
      TextureComparison::measure(job, reading.stamp, &reading.bytes, mipmaps, request.quality, spare)?;
    let answer: TextureEncodingComparison = TextureEncodingComparison {
      document_id: request.document_id,
      reference: self.label.clone(),
      read: comparison.read,
      is_kept,
      outcome: comparison.outcome,
      current: comparison.current.clone(),
      candidates: comparison.reports.clone(),
    };

    if comparison.reports.iter().any(|report| !report.is_kept) {
      log::warn!(
        "Not keeping every encode of '{}': {} are kept beside its readings, within the {} a document holds",
        self.label,
        format_bytes(comparison.held_bytes()),
        format_bytes(Self::KEPT_BYTES_CAP)
      );
    }

    self.lock().comparison = Some(Arc::new(comparison));

    Ok(answer)
  }

  /// What a save writes over the texture to make it hold `save.content`: a weighed encode of that reading, or the
  /// reading's own bytes as kept, with the format the descriptor beside them names.
  ///
  /// # Errors
  ///
  /// Returns an error when the texture has no file on disk, or the document no longer holds what the content is made
  /// of.
  pub(crate) fn require_write(&self, save: &TextureContentSave, has_alpha: bool) -> TauriResult<TextureWrite> {
    let path: PathBuf = self.require_files()?.texture.clone();

    match save.content.format {
      Some(format) => Ok(TextureWrite {
        path,
        expected: save.expected,
        bytes: self
          .require_comparison(save.content.read)?
          .require_for_save(format, has_alpha)?
          .write_to_bytes()?,
        descriptor_format: format.to_thm_format(has_alpha),
      }),
      None => {
        let reading: TextureReading = self.require_reading(save.content.read)?;

        Ok(TextureWrite {
          path,
          expected: save.expected,
          descriptor_format: Self::name_format(&DdsFile::read_metadata_from_bytes(&reading.bytes)?, has_alpha),
          bytes: reading.bytes.to_vec(),
        })
      }
    }
  }

  /// `content` as a picture, so the page shows what a save would write.
  ///
  /// # Errors
  ///
  /// Returns an error when the document no longer holds what the content is made of, or it does not decode.
  pub(crate) fn draw(&self, content: &TextureContent) -> TauriResult<Vec<u8>> {
    match content.format {
      Some(format) => Ok(self.require_comparison(content.read)?.require(format)?.to_png()?.bytes),
      None => Ok(
        DdsFile::read_from_bytes(&self.require_reading(content.read)?.bytes)?
          .to_png()?
          .bytes,
      ),
    }
  }

  /// The files a save writes, given the descriptor the save names.
  ///
  /// # Errors
  ///
  /// Returns an error when the texture has no file on disk, or `descriptor` is not the one beside it: a save must not
  /// write one texture's pixels beside another's descriptor.
  pub(crate) fn require_paired(&self, descriptor: &Path) -> TauriResult<&TextureFiles> {
    let files: &TextureFiles = self.require_files()?;

    if files.descriptor != descriptor {
      return Err(format!(
        "The open document is of '{}', whose descriptor is '{}', not '{}'",
        self.label,
        format_path(&files.descriptor),
        format_path(descriptor)
      ));
    }

    Ok(files)
  }

  fn require_files(&self) -> TauriResult<&TextureFiles> {
    self.files.as_ref().ok_or_else(|| {
      format!(
        "'{}' is served out of an archive, which has nowhere to be written",
        self.label
      )
    })
  }

  fn require_comparison(&self, read: Option<FileStamp>) -> TauriResult<Arc<TextureComparison>> {
    match &self.lock().comparison {
      Some(comparison) if comparison.read == read => Ok(Arc::clone(comparison)),
      Some(_) => Err(format!(
        "The formats of '{}' were weighed of another reading of it; weigh them again",
        self.label
      )),
      None => Err(format!("No formats of '{}' are weighed; weigh them first", self.label)),
    }
  }

  fn require_reading(&self, read: Option<FileStamp>) -> TauriResult<TextureReading> {
    self.find_reading(read).ok_or_else(|| {
      format!(
        "The pixels of '{}' as read then are not kept, as they were over {} or never weighed",
        self.label,
        format_bytes(Self::KEPT_BYTES_CAP)
      )
    })
  }

  fn find_reading(&self, read: Option<FileStamp>) -> Option<TextureReading> {
    self
      .lock()
      .readings
      .iter()
      .find(|reading| reading.stamp == read)
      .cloned()
  }

  /// Keeps a reading of a texture on disk while the cap allows, answering whether it is kept.
  fn keep(&self, reading: &TextureReading) -> bool {
    if self.files.is_none() {
      return false;
    }

    let mut held: MutexGuard<'_, TextureDocumentHeld> = self.lock();

    if held.readings.iter().any(|kept| kept.stamp == reading.stamp) {
      return true;
    }

    let kept: u64 = Self::sum_readings(&held);

    if kept + reading.bytes.len() as u64 > Self::KEPT_BYTES_CAP {
      log::warn!(
        "Not keeping '{}' as read, {} over the {} a document keeps: a save replacing it cannot be undone onto its pixels",
        self.label,
        format_bytes(reading.bytes.len() as u64),
        format_bytes(Self::KEPT_BYTES_CAP)
      );

      return false;
    }

    held.readings.push(reading.clone());

    true
  }

  /// The bytes the readings kept hold.
  fn kept_bytes(&self) -> u64 {
    Self::sum_readings(&self.lock())
  }

  fn sum_readings(held: &TextureDocumentHeld) -> u64 {
    held.readings.iter().map(|kept| kept.bytes.len() as u64).sum()
  }

  /// The texture as its file holds it now, which must be the reading `read`.
  fn read_file(&self, assets: &AssetMountState, read: Option<FileStamp>) -> TauriResult<TextureReading> {
    let Some(files) = &self.files else {
      let search: XraySearch = assets.search(&self.roots)?;
      let reference: String = self
        .source
        .to_reference()
        .ok_or_else(|| format!("'{}' names no texture of the roots", self.label))?;

      return Ok(TextureReading {
        stamp: None,
        bytes: Arc::new(search.read_asset(&Self::resolve(&search, &reference)?)?),
      });
    };

    let stamp: Option<FileStamp> = FileStamp::read(&files.texture)?;
    let bytes: Vec<u8> = xrf_fs::read(&files.texture)
      .map_err(|error| format!("Cannot read '{}': {error}", format_path(&files.texture)))?;

    if stamp != read || FileStamp::read(&files.texture)? != stamp {
      return Err(format!(
        "'{}' changed on disk since it was read, reload before weighing",
        format_path(&files.texture)
      ));
    }

    Ok(TextureReading {
      stamp,
      bytes: Arc::new(bytes),
    })
  }

  /// The `ETFormat` a descriptor names a texture stored as `metadata` says by, BC1 as `tfADXT1` where the descriptor
  /// `has_alpha`, as a written encode is named.
  fn name_format(metadata: &DdsMetadata, has_alpha: bool) -> Option<ThmFormat> {
    TextureEncodedDescriptor::format_of(metadata.format).map(|format| match format {
      ThmFormat::Dxt1 if has_alpha => ThmFormat::Dxt1Alpha,
      format => format,
    })
  }

  fn resolve(search: &XraySearch, reference: &str) -> TauriResult<XrayAsset> {
    search
      .resolve(XrayAssetType::Dds, reference)
      .map_err(|error| format!("Rejected texture '{reference}': {error}"))?
      .get_asset()
      .cloned()
      .ok_or_else(|| format!("Texture '{reference}' resolves to no file"))
  }

  /// What the document holds, whose every change replaces or adds one value whole, so a holder's panic leaves nothing
  /// half-written to recover from.
  fn lock(&self) -> MutexGuard<'_, TextureDocumentHeld> {
    self.held.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
