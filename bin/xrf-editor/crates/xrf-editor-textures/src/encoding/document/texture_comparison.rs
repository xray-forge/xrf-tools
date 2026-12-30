use std::sync::Arc;

use xrf_dds::{DdsEncodeAttempt, DdsEncodeCandidate, DdsEncoding, DdsFile, DdsMipChain, DdsMipmaps, ImageFormat};
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::FileStamp;
use xrf_editor_core::content::{ContentHold, ContentId, ContentStore};
use xrf_image::RgbaImage;
use xrf_job::{JobHandle, JobOutcome, JobScope};
use xrf_texture::{TextureEncodingFormat, TextureEncodingQuality};

use crate::encoding::document::texture_encode::TextureEncode;
use crate::encoding::{TextureEncodingCurrent, TextureEncodingReport};

/// Encodes of one reading of a document's texture, ready for a save in a chosen format.
///
/// A newer comparison replaces this one. The bytes are in the content store, which releases them when the comparison
/// drops, or earlier when over its budget; [`Self::list_reports`] tells which encodes are still held.
pub(crate) struct TextureComparison {
  /// Stamp of the encoded reading; `None` for a texture without its own file.
  pub read: Option<FileStamp>,
  /// Properties of the original texture, for the row the candidates are compared with.
  pub current: TextureEncodingCurrent,
  /// Whether every candidate was encoded.
  pub outcome: JobOutcome,
  /// Reports of every encoded candidate, held or not.
  reports: Vec<TextureEncodingReport>,
  encodes: Vec<TextureEncode>,
  /// BC1 whose alpha bit cuts out texels below half, the `tfADXT1` of a descriptor with alpha; `None` when the
  /// comparison was cancelled.
  ///
  /// The comparison itself shows the opaque BC1, which is identical when nothing is cut out.
  cut_out_bc1: Option<ContentId>,
  contents: ContentHold,
}

impl TextureComparison {
  /// Job phase of encoding the candidates, one step per candidate.
  pub(crate) const PHASE_WEIGH: &str = "weigh";

  /// Decodes `bytes` once, builds one mip chain with `mipmaps`, and encodes every candidate from it into `store`.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are not a texture, or a candidate cannot be encoded or stored.
  pub(crate) fn measure(
    job: &JobHandle,
    read: Option<FileStamp>,
    bytes: &[u8],
    mipmaps: DdsMipmaps,
    quality: TextureEncodingQuality,
    store: &ContentStore,
  ) -> TauriResult<Self> {
    let file: DdsFile = DdsFile::read_from_bytes(bytes)?;
    let base: RgbaImage = file.decode_rgba(0)?;
    let chain: DdsMipChain = DdsMipChain::build(base, mipmaps)?;

    let weighing: JobScope = job.enter(Self::PHASE_WEIGH, Some(DdsEncodeCandidate::ALL.len() as u64));
    let mut attempts: Vec<DdsEncodeAttempt> = Vec::with_capacity(DdsEncodeCandidate::ALL.len());
    let mut outcome: JobOutcome = JobOutcome::Completed;

    for candidate in DdsEncodeCandidate::ALL {
      if job.is_cancelled() {
        outcome = JobOutcome::Cancelled;
        break;
      }

      job.set_detail(Some(candidate.label().to_owned()));
      attempts.push(DdsEncodeAttempt::measure(&chain, candidate, quality.to_quality())?);
      weighing.advance();
    }

    job.set_detail(None);

    let cut_out_bc1: Option<DdsFile> = match outcome {
      JobOutcome::Completed => Some(
        DdsEncoding::new(ImageFormat::BC1RgbaUnorm, quality.to_quality())
          .with_cut_out()
          .encode(&chain)?,
      ),
      JobOutcome::Cancelled | JobOutcome::Failed => None,
    };

    Self::new(
      read,
      TextureEncodingCurrent::of(&file.metadata()),
      outcome,
      attempts,
      cut_out_bc1,
      store.hold(),
    )
  }

  /// Creates a comparison from finished encodes, storing their files in `contents`.
  ///
  /// # Errors
  ///
  /// Returns an error when a file cannot be serialized or stored.
  pub(crate) fn new(
    read: Option<FileStamp>,
    current: TextureEncodingCurrent,
    outcome: JobOutcome,
    attempts: Vec<DdsEncodeAttempt>,
    cut_out_bc1: Option<DdsFile>,
    contents: ContentHold,
  ) -> TauriResult<Self> {
    let reports: Vec<TextureEncodingReport> = attempts.iter().map(TextureEncodingReport::of).collect();
    let encodes: Vec<TextureEncode> = attempts
      .into_iter()
      .map(|attempt| {
        Ok(TextureEncode {
          candidate: attempt.candidate,
          content: contents.put(Arc::from(attempt.file.write_to_bytes()?))?,
        })
      })
      .collect::<TauriResult<_>>()?;
    let cut_out_bc1: Option<ContentId> = cut_out_bc1
      .map(|file| contents.put(Arc::from(file.write_to_bytes()?)))
      .transpose()?;

    Ok(Self {
      read,
      current,
      outcome,
      reports,
      encodes,
      cut_out_bc1,
      contents,
    })
  }

  /// Returns the report of every candidate, with `is_kept` read from the store now.
  ///
  /// Storing later content can release an earlier encode.
  pub(crate) fn list_reports(&self) -> Vec<TextureEncodingReport> {
    self
      .reports
      .iter()
      .map(|report| TextureEncodingReport {
        is_kept: self.encodes.iter().any(|encode| {
          TextureEncodingFormat::of(encode.candidate) == report.format && self.contents.contains(encode.content)
        }),
        ..report.clone()
      })
      .collect()
  }

  /// Returns the encoded file of one candidate.
  ///
  /// # Errors
  ///
  /// Returns an error when the format was not encoded, or the store released it.
  pub(crate) fn require(&self, format: TextureEncodingFormat) -> TauriResult<Arc<[u8]>> {
    let candidate: DdsEncodeCandidate = format.to_candidate();

    self
      .encodes
      .iter()
      .find(|encode| encode.candidate == candidate)
      .and_then(|encode| self.contents.get(encode.content))
      .ok_or_else(|| String::from("The formats weighed do not keep that one; weigh them again"))
  }

  /// Returns the encoded file a save writes for `format`: the cut-out BC1 (`tfADXT1`) with `has_alpha`, and otherwise
  /// the compared candidate.
  ///
  /// # Errors
  ///
  /// Returns an error when the format was not encoded, or the store released it.
  pub(crate) fn require_for_save(&self, format: TextureEncodingFormat, has_alpha: bool) -> TauriResult<Arc<[u8]>> {
    match (format, has_alpha) {
      (TextureEncodingFormat::Bc1, true) => self
        .cut_out_bc1
        .and_then(|content| self.contents.get(content))
        .ok_or_else(|| String::from("The weighing kept no cut-out BC1; weigh the formats again")),
      _ => self.require(format),
    }
  }
}
