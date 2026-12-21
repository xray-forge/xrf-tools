use std::sync::Arc;

use xrf_dds::{
  DdsEncodeAttempt, DdsEncodeCandidate, DdsEncoding, DdsFile, DdsMipChain, DdsMipmaps, ImageFormat, RgbaImage,
};
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::FileStamp;
use xrf_editor_core::content::{ContentHold, ContentId};
use xrf_job::{JobHandle, JobOutcome, JobScope};
use xrf_texture::{TextureEncodingFormat, TextureEncodingQuality};

use crate::encoding::document::texture_encode::TextureEncode;
use crate::encoding::{TextureEncodingCurrent, TextureEncodingReport};

/// The encodes one weighing made of one reading of a document's texture, named by the document until a newer weighing
/// replaces them or the document closes: what a save of a chosen format writes, found again rather than made again.
/// Their bytes are held in the content store, which lets the least recently reached go over its budget; the report
/// says which were held as the weighing ended.
pub(crate) struct TextureComparison {
  /// The stamp of the reading the encodes were made of; `None` for a texture with no file of its own.
  pub read: Option<FileStamp>,
  /// The pixels they were made of, for the row the candidates are read against.
  pub current: TextureEncodingCurrent,
  /// Whether every candidate was reached.
  pub outcome: JobOutcome,
  /// Every candidate weighed, held or not.
  pub reports: Vec<TextureEncodingReport>,
  encodes: Vec<TextureEncode>,
  /// BC1 with its one alpha bit cutting out texels below half, the `tfADXT1` a descriptor with alpha names; `None`
  /// where the comparison stopped first. The comparison shows the opaque BC1, identical wherever nothing is cut out.
  cut_out_bc1: Option<ContentId>,
}

impl TextureComparison {
  /// The phase a comparison reports while it weighs the candidates, its own loop over them, since the image crate
  /// encodes one candidate at a time.
  pub(crate) const PHASE_WEIGH: &str = "weigh";

  /// Weighs every candidate against the stored `bytes` of the reading `read`: decoded once, reduced once over
  /// `mipmaps`, and encoded from those levels at `quality`, the encodes held in `contents`.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are no texture, or a candidate cannot be encoded or held.
  pub(crate) fn measure(
    job: &JobHandle,
    read: Option<FileStamp>,
    bytes: &[u8],
    mipmaps: DdsMipmaps,
    quality: TextureEncodingQuality,
    contents: &ContentHold,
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
      contents,
    )
  }

  /// The comparison of `attempts` and the `cut_out_bc1` made beside them, their files held in `contents`.
  ///
  /// # Errors
  ///
  /// Returns an error when a file cannot be written or held.
  pub(crate) fn new(
    read: Option<FileStamp>,
    current: TextureEncodingCurrent,
    outcome: JobOutcome,
    attempts: Vec<DdsEncodeAttempt>,
    cut_out_bc1: Option<DdsFile>,
    contents: &ContentHold,
  ) -> TauriResult<Self> {
    let mut reports: Vec<TextureEncodingReport> = attempts.iter().map(TextureEncodingReport::of).collect();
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

    // Asked once every encode is in: a later one can let an earlier go.
    for report in &mut reports {
      report.is_kept = encodes.iter().any(|encode| {
        TextureEncodingFormat::of(encode.candidate) == report.format && contents.contains(encode.content)
      });
    }

    Ok(Self {
      read,
      current,
      outcome,
      reports,
      encodes,
      cut_out_bc1,
    })
  }

  /// The ids of every encode this comparison names, for its document to keep holding.
  pub(crate) fn list_contents(&self) -> impl Iterator<Item = ContentId> + '_ {
    self.encodes.iter().map(|encode| encode.content).chain(self.cut_out_bc1)
  }

  /// The encoded file's bytes for one candidate.
  ///
  /// # Errors
  ///
  /// Returns an error when this comparison did not finish encoding that format, or the store let it go.
  pub(crate) fn require(&self, format: TextureEncodingFormat, contents: &ContentHold) -> TauriResult<Arc<[u8]>> {
    let candidate: DdsEncodeCandidate = format.to_candidate();

    self
      .encodes
      .iter()
      .find(|encode| encode.candidate == candidate)
      .and_then(|encode| contents.get(encode.content))
      .ok_or_else(|| String::from("The formats weighed do not keep that one; weigh them again"))
  }

  /// The encoded file's bytes a save writes for `format`: the cut-out BC1 (`tfADXT1`) where the descriptor `has_alpha`,
  /// else the candidate as compared.
  ///
  /// # Errors
  ///
  /// Returns an error when this comparison did not finish encoding that format, or the store let it go.
  pub(crate) fn require_for_save(
    &self,
    format: TextureEncodingFormat,
    has_alpha: bool,
    contents: &ContentHold,
  ) -> TauriResult<Arc<[u8]>> {
    match (format, has_alpha) {
      (TextureEncodingFormat::Bc1, true) => self
        .cut_out_bc1
        .and_then(|content| contents.get(content))
        .ok_or_else(|| String::from("The weighing kept no cut-out BC1; weigh the formats again")),
      _ => self.require(format, contents),
    }
  }
}
