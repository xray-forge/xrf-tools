use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use xrf_dds::{DdsFile, DdsMetadata, DdsMipmaps};
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::{AssetMountState, FileStamp};
use xrf_editor_core::content::{ContentHold, ContentId, ContentStore};
use xrf_fs::format_path;
use xrf_job::JobHandle;
use xrf_texture::TextureEncodedDescriptor;
use xrf_thm::ThmFormat;
use xrf_vfs::{XrayAsset, XrayAssetType, XrayRoots, XraySearch};

use crate::describe::{TextureFiles, TextureSource};
use crate::edit::{TextureContentSave, TextureEditTargets, TextureWrite};
use crate::encoding::{
  TextureComparison, TextureContent, TextureEncodingComparison, TexturesCompareRequest, TexturesOpenDocumentRequest,
};

/// One texture the editor has open, held until the editor lets it go: the stored bytes of each reading of its file that
/// was weighed, so a save can write them back after another save replaced them, and the encodes the last weighing
/// made. The page names what it holds by [`TextureContent`], which is how an undo past a save that re-encoded writes
/// the pixels it replaced rather than encoding the encoded ones again. The bytes are in the content store, which the
/// page tells what its steps still reach ([`TextureDocument::retain`]).
pub struct TextureDocument {
  /// What to call the texture in a message.
  pub(crate) label: String,
  pub(crate) source: TextureSource,
  pub(crate) roots: XrayRoots,
  /// The texture's two files on disk, or none for one served out of an archive, which has nowhere to be written.
  pub(crate) files: Option<TextureFiles>,
  contents: ContentHold,
  held: Mutex<TextureDocumentHeld>,
}

/// What a document names, which weighing changes.
#[derive(Default)]
struct TextureDocumentHeld {
  readings: Vec<TextureReading>,
  comparison: Option<Arc<TextureComparison>>,
}

/// One reading of the texture's file: its stamp, and the id its stored bytes are held under.
#[derive(Clone, Copy)]
struct TextureReading {
  stamp: Option<FileStamp>,
  content: ContentId,
}

impl TextureDocument {
  /// The document of the texture `request` names, its files located as `describe` locates them, holding its bytes in
  /// `store`. Nothing is read until it is weighed.
  ///
  /// # Errors
  ///
  /// Returns an error when the roots cannot be mounted or the texture resolves to nothing.
  pub(crate) fn open(
    request: &TexturesOpenDocumentRequest,
    assets: &AssetMountState,
    store: &ContentStore,
  ) -> TauriResult<Self> {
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
      contents: store.hold(),
      held: Mutex::default(),
    })
  }

  /// Weighs every candidate against the reading `request.read` names, as kept or as the file holds it now, holding that
  /// reading's bytes and the encodes in the content store; the encodes of the weighing before are let go.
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
    let bytes: Arc<[u8]> = match self.find_reading(request.read) {
      Some(bytes) => bytes,
      None => self.read_file(assets, request.read)?,
    };
    let comparison: TextureComparison =
      TextureComparison::measure(job, request.read, &bytes, mipmaps, request.quality, &self.contents)?;
    // Held after the encodes, so the store lets them go before the pixels a save writes back.
    let is_kept: bool = self.keep(request.read, bytes)?;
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
        "Not every encode of '{}' is held: the content store let the least recently reached go within its budget",
        self.label
      );
    }

    let mut held: MutexGuard<'_, TextureDocumentHeld> = self.lock();

    held.comparison = Some(Arc::new(comparison));
    self.hold_named(&held);

    Ok(answer)
  }

  /// Lets go of the readings no content in `reached` is made of, and of their bytes: what the page's steps, its edits
  /// and what the files say still reach. The last weighing's encodes stay, as the page shows them.
  pub(crate) fn retain(&self, reached: &[TextureContent]) {
    let mut held: MutexGuard<'_, TextureDocumentHeld> = self.lock();

    held
      .readings
      .retain(|reading| reached.iter().any(|content| content.read == reading.stamp));
    self.hold_named(&held);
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
          .require_for_save(format, has_alpha, &self.contents)?
          .to_vec(),
        descriptor_format: format.to_thm_format(has_alpha),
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

  /// `content` as a picture, so the page shows what a save would write.
  ///
  /// # Errors
  ///
  /// Returns an error when the document no longer holds what the content is made of, or it does not decode.
  pub(crate) fn draw(&self, content: &TextureContent) -> TauriResult<Vec<u8>> {
    let bytes: Arc<[u8]> = match content.format {
      Some(format) => self.require_comparison(content.read)?.require(format, &self.contents)?,
      None => self.require_reading(content.read)?,
    };

    Ok(DdsFile::read_from_bytes(&bytes)?.to_png()?.bytes)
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

  fn require_reading(&self, read: Option<FileStamp>) -> TauriResult<Arc<[u8]>> {
    self.find_reading(read).ok_or_else(|| {
      format!(
        "The pixels of '{}' as read then are not kept: never weighed, or let go within the content store's budget",
        self.label
      )
    })
  }

  /// The stored bytes of the reading `read`, where the store still holds them.
  fn find_reading(&self, read: Option<FileStamp>) -> Option<Arc<[u8]>> {
    let reading: TextureReading = self
      .lock()
      .readings
      .iter()
      .find(|reading| reading.stamp == read)
      .copied()?;

    self.contents.get(reading.content)
  }

  /// Holds the `bytes` of the reading `read` of a texture on disk, answering whether the store kept them; one out of an
  /// archive is never written back, so its pixels are not held.
  fn keep(&self, read: Option<FileStamp>, bytes: Arc<[u8]>) -> TauriResult<bool> {
    if self.files.is_none() {
      return Ok(false);
    }

    let content: ContentId = self.contents.put(bytes)?;
    let mut held: MutexGuard<'_, TextureDocumentHeld> = self.lock();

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

  /// Holds what `held` names, letting go of the rest.
  fn hold_named(&self, held: &TextureDocumentHeld) {
    self.contents.retain(
      held
        .readings
        .iter()
        .map(|reading| reading.content)
        .chain(held.comparison.iter().flat_map(|comparison| comparison.list_contents())),
    );
  }

  /// The texture as its file holds it now, which must be the reading `read`.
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
