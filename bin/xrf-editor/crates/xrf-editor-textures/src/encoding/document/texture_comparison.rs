use xrf_dds::{
  DdsEncodeAttempt, DdsEncodeCandidate, DdsEncoding, DdsFile, DdsMipChain, DdsMipmaps, ImageFormat, RgbaImage,
};
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::FileStamp;
use xrf_job::{JobHandle, JobOutcome, JobScope};
use xrf_texture::{TextureEncodingFormat, TextureEncodingQuality};

use crate::encoding::{TextureEncodingCurrent, TextureEncodingReport};

/// The encodes one weighing made of one reading of a document's texture, kept by the document until a newer weighing
/// replaces them or the document closes: what a save of a chosen format writes, found again rather than made again.
/// Those over the bytes the document can spare are weighed and not kept, the largest first, and the report says so.
pub(crate) struct TextureComparison {
  /// The stamp of the reading the encodes were made of; `None` for a texture with no file of its own.
  pub read: Option<FileStamp>,
  /// The pixels they were made of, for the row the candidates are read against.
  pub current: TextureEncodingCurrent,
  /// Whether every candidate was reached.
  pub outcome: JobOutcome,
  /// Every candidate weighed, kept or not.
  pub reports: Vec<TextureEncodingReport>,
  /// The encodes kept.
  attempts: Vec<DdsEncodeAttempt>,
  /// BC1 with its one alpha bit cutting out texels below half, the `tfADXT1` a descriptor with alpha names, kept with the
  /// BC1; `None` where the comparison stopped first or BC1 is not kept. The comparison shows the opaque BC1, identical
  /// wherever nothing is cut out.
  cut_out_bc1: Option<DdsFile>,
}

impl TextureComparison {
  /// The phase a comparison reports while it weighs the candidates, its own loop over them, since the image crate
  /// encodes one candidate at a time.
  pub(crate) const PHASE_WEIGH: &str = "weigh";

  /// Weighs every candidate against the stored `bytes` of the reading `read`: decoded once, reduced once over
  /// `mipmaps`, and encoded from those levels at `quality`, keeping the encodes within `spare` bytes.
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
    spare: u64,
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

    Ok(Self::new(
      read,
      TextureEncodingCurrent::of(&file.metadata()),
      outcome,
      attempts,
      cut_out_bc1,
      spare,
    ))
  }

  /// The comparison of `attempts` and the `cut_out_bc1` made beside them, keeping the encodes within `spare` bytes.
  pub(crate) fn new(
    read: Option<FileStamp>,
    current: TextureEncodingCurrent,
    outcome: JobOutcome,
    attempts: Vec<DdsEncodeAttempt>,
    cut_out_bc1: Option<DdsFile>,
    spare: u64,
  ) -> Self {
    let mut comparison: Self = Self {
      read,
      current,
      outcome,
      reports: attempts.iter().map(TextureEncodingReport::of).collect(),
      attempts,
      cut_out_bc1,
    };

    comparison.fit(spare);
    comparison
  }

  /// The bytes the encodes kept hold.
  pub(crate) fn held_bytes(&self) -> u64 {
    self
      .attempts
      .iter()
      .map(|attempt| Self::bytes_of(&attempt.file))
      .chain(self.cut_out_bc1.iter().map(Self::bytes_of))
      .sum()
  }

  /// Lets the largest encodes go until those kept hold at most `spare` bytes, the cut-out BC1 going with the BC1.
  fn fit(&mut self, spare: u64) {
    while self.held_bytes() > spare {
      let Some(largest) = (0..self.attempts.len()).max_by_key(|index| self.held_bytes_of(*index)) else {
        break;
      };
      let dropped: DdsEncodeAttempt = self.attempts.remove(largest);

      if dropped.candidate == DdsEncodeCandidate::Bc1 {
        self.cut_out_bc1 = None;
      }
    }

    for report in &mut self.reports {
      report.is_kept = self
        .attempts
        .iter()
        .any(|attempt| TextureEncodingFormat::of(attempt.candidate) == report.format);
    }
  }

  /// The bytes letting the encode at `index` go frees.
  fn held_bytes_of(&self, index: usize) -> u64 {
    let attempt: &DdsEncodeAttempt = &self.attempts[index];
    let cut_out: u64 = match attempt.candidate {
      DdsEncodeCandidate::Bc1 => self.cut_out_bc1.as_ref().map_or(0, Self::bytes_of),
      _ => 0,
    };

    Self::bytes_of(&attempt.file) + cut_out
  }

  fn bytes_of(file: &DdsFile) -> u64 {
    file.get_data().len() as u64
  }

  /// The encoded file for one candidate, or nothing when this comparison does not keep it.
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
  /// Returns an error when this comparison did not finish encoding that format, or does not keep it.
  pub(crate) fn require(&self, format: TextureEncodingFormat) -> TauriResult<&DdsFile> {
    self
      .get(format)
      .ok_or_else(|| String::from("The formats weighed do not keep that one; weigh them again"))
  }

  /// The encoded file a save writes for `format`: the cut-out BC1 (`tfADXT1`) where the descriptor `has_alpha`, else
  /// the candidate as compared.
  ///
  /// # Errors
  ///
  /// Returns an error when this comparison did not finish encoding that format, or does not keep it.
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
