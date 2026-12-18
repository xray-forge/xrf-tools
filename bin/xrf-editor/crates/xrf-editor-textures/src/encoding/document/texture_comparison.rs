use xrf_dds::{
  DdsEncodeAttempt, DdsEncodeCandidate, DdsEncoding, DdsFile, DdsMipChain, DdsMipmaps, ImageFormat, RgbaImage,
};
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::FileStamp;
use xrf_job::{JobHandle, JobOutcome, JobScope};
use xrf_texture::{TextureEncodingFormat, TextureEncodingQuality};

use crate::encoding::TextureEncodingCurrent;

/// The encodes one weighing made of one reading of a document's texture, kept by the document until a newer weighing
/// replaces them or the document closes: what a save of a chosen format writes, found again rather than made again.
pub(crate) struct TextureComparison {
  /// The stamp of the reading the encodes were made of; `None` for a texture with no file of its own.
  pub read: Option<FileStamp>,
  /// The pixels they were made of, for the row the candidates are read against.
  pub current: TextureEncodingCurrent,
  /// Whether every candidate was reached.
  pub outcome: JobOutcome,
  pub attempts: Vec<DdsEncodeAttempt>,
  /// BC1 with its one alpha bit cutting out texels below half, the `tfADXT1` a descriptor with alpha names; `None`
  /// where the comparison stopped first. The comparison shows the opaque BC1, identical wherever nothing is cut out.
  pub cut_out_bc1: Option<DdsFile>,
}

impl TextureComparison {
  /// The phase a comparison reports while it weighs the candidates, its own loop over them, since the image crate
  /// encodes one candidate at a time.
  pub(crate) const PHASE_WEIGH: &str = "weigh";

  /// Weighs every candidate against the stored `bytes` of the reading `read`: decoded once, reduced once over
  /// `mipmaps`, and encoded from those levels at `quality`.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are no texture, or a candidate cannot be encoded.
  pub(crate) fn measure(
    job: &JobHandle,
    read: Option<FileStamp>,
    bytes: &[u8],
    mipmaps: DdsMipmaps,
    quality: TextureEncodingQuality,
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

    Ok(Self {
      read,
      current: TextureEncodingCurrent::of(&file.metadata()),
      outcome,
      attempts,
      cut_out_bc1,
    })
  }

  /// The encoded file for one candidate, or nothing when this comparison never weighed it.
  pub(crate) fn get(&self, format: TextureEncodingFormat) -> Option<&DdsFile> {
    let candidate: DdsEncodeCandidate = format.to_candidate();

    self
      .attempts
      .iter()
      .find(|attempt| attempt.candidate == candidate)
      .map(|attempt| &attempt.file)
  }

  /// The encoded file for one candidate.
  ///
  /// # Errors
  ///
  /// Returns an error when this comparison did not finish encoding that format.
  pub(crate) fn require(&self, format: TextureEncodingFormat) -> TauriResult<&DdsFile> {
    self
      .get(format)
      .ok_or_else(|| String::from("The formats weighed do not carry that one; weigh them again"))
  }

  /// The encoded file a save writes for `format`: the cut-out BC1 (`tfADXT1`) where the descriptor `has_alpha`, else
  /// the candidate as compared.
  ///
  /// # Errors
  ///
  /// Returns an error when this comparison did not finish encoding that format.
  pub(crate) fn require_for_save(&self, format: TextureEncodingFormat, has_alpha: bool) -> TauriResult<&DdsFile> {
    match (format, has_alpha, &self.cut_out_bc1) {
      (TextureEncodingFormat::Bc1, true, Some(file)) => Ok(file),
      (TextureEncodingFormat::Bc1, true, None) => Err(String::from(
        "The weighing stopped before its cut-out BC1; weigh the formats again",
      )),
      _ => self.require(format),
    }
  }
}
