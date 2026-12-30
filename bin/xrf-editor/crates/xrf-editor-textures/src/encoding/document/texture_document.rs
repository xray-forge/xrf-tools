use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use xray_texture_build::TextureEncodedDescriptor;
use xray_thm::ThmFormat;
use xrf_dds::{DdsFile, DdsMetadata, DdsMipmaps};
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::{AssetMountState, FileStamp};
use xrf_editor_core::content::{ContentHold, ContentId, ContentStore};
use xrf_fs::format_path;
use xrf_job::JobHandle;
use xrf_vfs::{XrayAsset, XrayAssetType, XrayRoots, XraySearch};

use crate::describe::{TextureFiles, TextureSource};
use crate::edit::{TextureContentSave, TextureEditTargets, TextureWrite};
use crate::encoding::{
  TextureComparison, TextureContent, TextureEncodingComparison, TexturesCompareRequest, TexturesOpenDocumentRequest,
};

/// Open texture with the stored bytes of each compared reading of its file and the encodes of the last comparison.
///
/// The page names what it needs by `TextureContent`, so an undo past a save that encoded the texture writes back the
/// replaced pixels, without encoding again. The bytes are in the content store until `TextureDocument::retain` releases
/// them or the store's budget does.
pub struct TextureDocument {
  /// Display name for messages.
  pub(crate) label: String,
  pub(crate) source: TextureSource,
  pub(crate) roots: XrayRoots,
  /// Texture's two files on disk, or `None` for an archived texture, which cannot be written.
  pub(crate) files: Option<TextureFiles>,
  store: ContentStore,
  /// Bytes of the readings; each comparison holds its own encodes.
  contents: ContentHold,
  held: Mutex<TextureDocumentHeld>,
}

/// Readings and comparison of a document, guarded by its lock.
#[derive(Default)]
struct TextureDocumentHeld {
  readings: Vec<TextureReading>,
  comparison: Option<Arc<TextureComparison>>,
}

/// Reading of the texture's file: its stamp and the id of its stored bytes.
#[derive(Clone, Copy)]
struct TextureReading {
  stamp: Option<FileStamp>,
  content: ContentId,
}

impl TextureDocument {
  /// Opens a document of the requested texture, with its files located as a description locates them.
  ///
  /// The texture is not read until it is compared.
  ///
  /// # Errors
  ///
  /// Returns an error when the roots cannot be mounted or the texture is not found.
  pub(crate) fn open(
    request: &TexturesOpenDocumentRequest,
    assets: &AssetMountState,
    store: &ContentStore,
  ) -> TauriResult<Self> {
    let files: Option<TextureFiles> = match &request.source {
      // The user may pick either file of the texture, so use the `.dds` even when the descriptor was named.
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
      store: store.clone(),
      contents: store.hold(),
      held: Mutex::default(),
    })
  }

  /// Compares every candidate format with the reading `request.read`, from its kept bytes or from the file.
  ///
  /// The bytes of the reading and the new encodes are kept, and the previous comparison is released.
  ///
  /// # Errors
  ///
  /// Returns an error when the file has changed since that reading, cannot be read, or is not a texture.
  pub(crate) fn weigh(
    &self,
    job: &JobHandle,
    request: &TexturesCompareRequest,
    mipmaps: DdsMipmaps,
    assets: &AssetMountState,
  ) -> TauriResult<TextureEncodingComparison> {
    let bytes: Arc<[u8]> = match self.find_reading(request.read) {
      Some(bytes) => bytes,
      None => self.read_file(assets, request.read)?,
    };
    let comparison: TextureComparison =
      TextureComparison::measure(job, request.read, &bytes, mipmaps, request.quality, &self.store)?;
    // Stored after the encodes, so the store releases them before the pixels a save writes back. The reports read
    // `is_kept` after this.
    let is_kept: bool = self.keep(request.read, bytes)?;
    let answer: TextureEncodingComparison = TextureEncodingComparison {
      document_id: request.document_id,
      reference: self.label.clone(),
      read: comparison.read,
      is_kept,
      outcome: comparison.outcome,
      current: comparison.current.clone(),
      candidates: comparison.list_reports(),
    };

    if answer.candidates.iter().any(|report| !report.is_kept) {
      log::warn!(
        "Not every encode of '{}' is held: the content store let the least recently reached go within its budget",
        self.label
      );
    }

    // The previous comparison releases its encodes once no save or draw reads it.
    self.lock().comparison = Some(Arc::new(comparison));

    Ok(answer)
  }

  /// Releases the readings that no content in `reached` uses. The encodes of the last comparison stay.
  pub(crate) fn retain(&self, reached: &[TextureContent]) {
    let mut held: MutexGuard<'_, TextureDocumentHeld> = self.lock();

    held
      .readings
      .retain(|reading| reached.iter().any(|content| content.read == reading.stamp));
    self
      .contents
      .retain(held.readings.iter().map(|reading| reading.content));
  }

  /// Returns the bytes a save writes for `save.content`, an encode or the kept original, with the format for the
  /// descriptor.
  ///
  /// # Errors
  ///
  /// Returns an error when the texture has no file on disk, or the content is no longer held.
  pub(crate) fn require_write(&self, save: &TextureContentSave, has_alpha: bool) -> TauriResult<TextureWrite> {
    let path: PathBuf = self.require_files()?.texture.clone();

    match save.content.format {
      Some(format) => Ok(TextureWrite {
        path,
        expected: save.expected,
        bytes: self
          .require_comparison(save.content.read)?
          .require_for_save(format, has_alpha)?
          .to_vec(),
        descriptor_format: TextureEncodedDescriptor::format_of_encoding(format, has_alpha),
      }),
      None => {
        let bytes: Arc<[u8]> = self.require_reading(save.content.read)?;

        Ok(TextureWrite {
          path,
          expected: save.expected,
          descriptor_format: Self::name_format(&DdsFile::read_metadata_from_bytes(&bytes)?, has_alpha),
          bytes: bytes.to_vec(),
        })
      }
    }
  }

  /// Returns `content` as a PNG, showing what a save would write.
  ///
  /// # Errors
  ///
  /// Returns an error when the content is no longer held or does not decode.
  pub(crate) fn draw(&self, content: &TextureContent) -> TauriResult<Vec<u8>> {
    let bytes: Arc<[u8]> = match content.format {
      Some(format) => self.require_comparison(content.read)?.require(format)?,
      None => self.require_reading(content.read)?,
    };

    Ok(DdsFile::read_from_bytes(&bytes)?.to_png()?.bytes)
  }

  /// Returns the files a save writes, requiring `descriptor` to be the one of this texture.
  ///
  /// # Errors
  ///
  /// Returns an error when the texture has no file on disk, or `descriptor` belongs to another texture.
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

  fn require_reading(&self, read: Option<FileStamp>) -> TauriResult<Arc<[u8]>> {
    self.find_reading(read).ok_or_else(|| {
      format!(
        "The pixels of '{}' as read then are not kept: never weighed, or let go within the content store's budget",
        self.label
      )
    })
  }

  /// Returns the bytes of the reading `read` when the store still holds them.
  fn find_reading(&self, read: Option<FileStamp>) -> Option<Arc<[u8]>> {
    let reading: TextureReading = self
      .lock()
      .readings
      .iter()
      .find(|reading| reading.stamp == read)
      .copied()?;

    self.contents.get(reading.content)
  }

  /// Stores the bytes of the reading `read` and returns whether the store kept them.
  ///
  /// An archived texture is never written back, so its bytes are not stored.
  fn keep(&self, read: Option<FileStamp>, bytes: Arc<[u8]>) -> TauriResult<bool> {
    if self.files.is_none() {
      return Ok(false);
    }

    // Stored under the document's lock, so a concurrent `retain` cannot release the reading before it is listed.
    let mut held: MutexGuard<'_, TextureDocumentHeld> = self.lock();
    let content: ContentId = self.contents.put(bytes)?;

    held.readings.retain(|reading| reading.stamp != read);
    held.readings.push(TextureReading { stamp: read, content });

    let is_kept: bool = self.contents.contains(content);

    if !is_kept {
      log::warn!(
        "Not keeping '{}' as read, over the content store's budget alone: a save replacing it cannot be undone onto its \
         pixels",
        self.label
      );
    }

    Ok(is_kept)
  }

  /// Reads the texture from its file, which must still be the reading `read`.
  fn read_file(&self, assets: &AssetMountState, read: Option<FileStamp>) -> TauriResult<Arc<[u8]>> {
    let Some(files) = &self.files else {
      let search: XraySearch = assets.search(&self.roots)?;
      let reference: String = self
        .source
        .to_reference()
        .ok_or_else(|| format!("'{}' names no texture of the roots", self.label))?;

      return Ok(Arc::from(search.read_asset(&Self::resolve(&search, &reference)?)?));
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

    Ok(Arc::from(bytes))
  }

  /// Returns the `ETFormat` for a stored texture, with BC1 as `tfADXT1` when the descriptor `has_alpha`.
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

  /// Locks the document's state. Every change replaces or adds one whole value, so a poisoned lock is safe to recover.
  fn lock(&self) -> MutexGuard<'_, TextureDocumentHeld> {
    self.held.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
