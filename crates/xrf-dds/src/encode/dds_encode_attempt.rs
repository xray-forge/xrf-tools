use std::time::{Duration, Instant};

use image_dds::Quality;
use xrf_error::{XrfError, XrfResult};
use xrf_image::RgbaImage;

use crate::encode::dds_encode_candidate::DdsEncodeCandidate;
use crate::encode::dds_encoding::DdsEncoding;
use crate::encode::dds_image_difference::DdsImageDifference;
use crate::file::dds_file::DdsFile;
use crate::mip::dds_mip_chain::DdsMipChain;

/// Texture encoded as one candidate format, with its cost and loss.
///
/// It keeps the encoded file, so accepting a candidate does not encode it again.
pub struct DdsEncodeAttempt {
  pub candidate: DdsEncodeCandidate,
  /// Encoded texture, ready to be written or uploaded.
  pub file: DdsFile,
  /// Bytes of the file, header included.
  pub file_bytes: u64,
  /// Bytes of the uploaded texture: the payload with its whole mip chain, without the header.
  pub gpu_bytes: u64,
  pub encode_duration: Duration,
  /// Difference of the encoded base level from the pixels it was given.
  ///
  /// For a texture already stored in a lossy format this is only the loss the new encoding adds.
  pub difference: DdsImageDifference,
}

impl DdsEncodeAttempt {
  /// Encodes a chain as one candidate and compares the result with the chain's base level.
  ///
  /// # Errors
  ///
  /// Returns an error when the chain holds no levels, the encoder refuses the pixels, or the encoded texture cannot be
  /// decoded back.
  pub fn measure(chain: &DdsMipChain, candidate: DdsEncodeCandidate, quality: Quality) -> XrfResult<Self> {
    let (file, encode_duration): (DdsFile, Duration) = Self::encode(chain, candidate, quality)?;
    let reference: &RgbaImage = chain.levels().first().ok_or_else(Self::refuse_empty)?;

    Self::compare(candidate, file, encode_duration, reference)
  }

  /// Measures as [`Self::measure`] does, for a chain not needed again.
  ///
  /// The levels below the base are freed after encoding and before the comparison, which lowers peak memory.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`Self::measure`].
  pub fn measure_last(chain: DdsMipChain, candidate: DdsEncodeCandidate, quality: Quality) -> XrfResult<Self> {
    let (file, encode_duration): (DdsFile, Duration) = Self::encode(&chain, candidate, quality)?;
    let reference: RgbaImage = chain.into_base().ok_or_else(Self::refuse_empty)?;

    Self::compare(candidate, file, encode_duration, &reference)
  }

  /// Encodes the chain as `candidate` and returns the time it took.
  fn encode(chain: &DdsMipChain, candidate: DdsEncodeCandidate, quality: Quality) -> XrfResult<(DdsFile, Duration)> {
    let started: Instant = Instant::now();
    let file: DdsFile = DdsEncoding::new(candidate.to_image_format(), quality).encode(chain)?;

    Ok((file, started.elapsed()))
  }

  fn refuse_empty() -> XrfError {
    XrfError::invalid("Cannot measure a chain holding no levels")
  }

  /// Creates the attempt of an encoded `file`, comparing its base level with `reference`.
  fn compare(
    candidate: DdsEncodeCandidate,
    file: DdsFile,
    encode_duration: Duration,
    reference: &RgbaImage,
  ) -> XrfResult<Self> {
    let metadata = file.metadata();

    Ok(Self {
      candidate,
      file_bytes: metadata.file_size,
      // Measured from the encoder's payload, so it cannot disagree with the file as block arithmetic could.
      gpu_bytes: metadata.file_size.saturating_sub(metadata.metadata_size),
      encode_duration,
      difference: file.compare_rgba(0, reference)?,
      file,
    })
  }
}

#[cfg(test)]
mod tests {
  use image_dds::Quality;
  use xrf_error::XrfResult;
  use xrf_image::{Rgba, RgbaImage};

  use super::DdsEncodeAttempt;
  use crate::encode::dds_encode_candidate::DdsEncodeCandidate;
  use crate::mip::dds_mip_chain::DdsMipChain;
  use crate::mip::dds_mip_filter::DdsMipFilter;
  use crate::mip::dds_mipmaps::DdsMipmaps;

  fn noisy(width: u32, height: u32) -> RgbaImage {
    RgbaImage::from_fn(width, height, |x, y| {
      Rgba([
        (x * 7 + y * 13) as u8,
        (x * 31 + y * 3) as u8,
        (x * 17 + y * 29) as u8,
        u8::MAX,
      ])
    })
  }

  #[test]
  fn prices_each_candidate_against_the_pixels_it_was_given() -> XrfResult {
    let chain: DdsMipChain = DdsMipChain::build(noisy(32, 32), DdsMipmaps::Filtered(DdsMipFilter::Kaiser))?;

    let uncompressed: DdsEncodeAttempt = DdsEncodeAttempt::measure(&chain, DdsEncodeCandidate::Rgba8, Quality::Fast)?;
    let compressed: DdsEncodeAttempt = DdsEncodeAttempt::measure(&chain, DdsEncodeCandidate::Bc1, Quality::Fast)?;

    // Four bytes a pixel over the base and every level below it.
    assert_eq!(uncompressed.gpu_bytes, (1024 + 256 + 64 + 16 + 4 + 1) * 4);
    assert_eq!(
      uncompressed.difference.psnr, None,
      "Expect no loss where nothing is compressed"
    );

    // BC1 spends eight bytes on each 4x4 block, and a level smaller than one block still takes a whole one.
    assert_eq!(compressed.gpu_bytes, (64 + 16 + 4 + 1 + 1 + 1) * 8);
    assert!(
      compressed.difference.psnr.is_some_and(|psnr| psnr > 0.0),
      "Expect a block format to cost something measurable"
    );

    assert!(compressed.file_bytes > compressed.gpu_bytes);

    Ok(())
  }

  #[test]
  fn measures_a_chain_encoded_for_the_last_time_as_one_kept() -> XrfResult {
    let chain = || DdsMipChain::build(noisy(32, 32), DdsMipmaps::Filtered(DdsMipFilter::Kaiser));
    let kept: DdsEncodeAttempt = DdsEncodeAttempt::measure(&chain()?, DdsEncodeCandidate::Bc3, Quality::Fast)?;
    let last: DdsEncodeAttempt = DdsEncodeAttempt::measure_last(chain()?, DdsEncodeCandidate::Bc3, Quality::Fast)?;

    assert_eq!(last.file.write_to_bytes()?, kept.file.write_to_bytes()?);
    assert_eq!(last.difference, kept.difference);
    assert_eq!((last.file_bytes, last.gpu_bytes), (kept.file_bytes, kept.gpu_bytes));

    Ok(())
  }
}
