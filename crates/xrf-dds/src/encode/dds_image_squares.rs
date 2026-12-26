use xrf_error::{XrfError, XrfResult};

use crate::encode::dds_image_difference::DdsImageDifference;

/// Sums of squared channel differences over the compared pixels, from which [`DdsImageDifference`] is computed.
///
/// Pieces of one comparison add up in any order to the same total, since squares of 8-bit differences are whole
/// numbers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct DdsImageSquares {
  squares: [u64; DdsImageDifference::CHANNELS],
  pixels: u64,
}

impl DdsImageSquares {
  /// Sums the squares of two runs of RGBA pixels of equal length.
  pub(crate) fn of(reference: &[u8], candidate: &[u8]) -> Self {
    let mut squares: [u64; DdsImageDifference::CHANNELS] = [0; DdsImageDifference::CHANNELS];
    let (reference, _) = reference.as_chunks::<{ DdsImageDifference::CHANNELS }>();
    let (candidate, _) = candidate.as_chunks::<{ DdsImageDifference::CHANNELS }>();

    for (left, right) in reference.iter().zip(candidate) {
      for (total, (left, right)) in squares.iter_mut().zip(left.iter().zip(right)) {
        let difference: u64 = u64::from(left.abs_diff(*right));

        *total += difference * difference;
      }
    }

    Self {
      squares,
      pixels: reference.len().min(candidate.len()) as u64,
    }
  }

  /// Returns the sum of both comparisons.
  pub(crate) fn add(self, other: Self) -> Self {
    let mut squares: [u64; DdsImageDifference::CHANNELS] = self.squares;

    for (total, other) in squares.iter_mut().zip(other.squares) {
      *total += other;
    }

    Self {
      squares,
      pixels: self.pixels + other.pixels,
    }
  }

  /// Computes the difference from the sums.
  ///
  /// # Errors
  ///
  /// Returns an error when no pixel was compared.
  pub(crate) fn finish(self) -> XrfResult<DdsImageDifference> {
    if self.pixels == 0 {
      return Err(XrfError::invalid("Cannot compare images with no pixels"));
    }

    // Exact in `f64`: a 4096² picture's total stays far below 2^53.
    let pixels: f64 = self.pixels as f64;
    let channel_rmse: [f64; DdsImageDifference::CHANNELS] = self.squares.map(|total| (total as f64 / pixels).sqrt());
    let rmse: f64 = (self.squares.iter().sum::<u64>() as f64 / (pixels * DdsImageDifference::CHANNELS as f64)).sqrt();

    Ok(DdsImageDifference {
      channel_rmse,
      rmse,
      // Undefined at zero error.
      psnr: (rmse > 0.0).then(|| 20.0 * (f64::from(u8::MAX) / rmse).log10()),
    })
  }
}
