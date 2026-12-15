use std::ops::ControlFlow;

/// xrLC's image rescaler (`imf_Process`, `xrLC_Light/xrImage_Resampler.cpp`, Dale Schumacher's "Filtered Image
/// Rescaling"), with which RMS compression tries a chart at a smaller size: rows then columns, each output byte the sum
/// of its source bytes by their filter weights, not normalised, rounded and clamped, the fourth with half a step more,
/// a source pixel past an edge mirrored back.
pub enum LightmapResampler {
  /// `imf_filter`: the cubic `2|t|³ - 3|t|² + 1` within one pixel, which grows a chart back.
  Cubic,
  /// `imf_lanczos3`: Lanczos within three pixels, which shrinks a chart.
  Lanczos3,
}

/// One source pixel's weight in an output pixel.
struct Contribution {
  pixel: usize,
  weight: f32,
}

impl LightmapResampler {
  /// `pixels`, `width` by `height`, rescaled to `to_width` by `to_height`. Each side must be over one.
  pub fn resample(&self, pixels: &[[u8; 4]], width: u32, height: u32, to_width: u32, to_height: u32) -> Vec<[u8; 4]> {
    let mut result: Vec<[u8; 4]> = Vec::with_capacity((to_width * to_height) as usize);
    let _: ControlFlow<()> = self.try_for_each_row(pixels, width, height, to_width, to_height, |row| {
      result.extend_from_slice(row);

      ControlFlow::Continue(())
    });

    result
  }

  /// [`Self::resample`] a row at a time, each given to `visit` from the first until it breaks.
  pub(crate) fn try_for_each_row<B>(
    &self,
    pixels: &[[u8; 4]],
    width: u32,
    height: u32,
    to_width: u32,
    to_height: u32,
    mut visit: impl FnMut(&[[u8; 4]]) -> ControlFlow<B>,
  ) -> ControlFlow<B> {
    let (width, height, to_width, to_height) = (width as usize, height as usize, to_width as usize, to_height as usize);
    let columns: Vec<Vec<Contribution>> = self.get_contributions(width, to_width);
    // Each source row rescaled, its bytes held as the floats the columns sum.
    let mut across: Vec<[f32; 4]> = Vec::with_capacity(to_width * height);
    let mut source: Vec<[f32; 4]> = Vec::with_capacity(width);

    for row in pixels.chunks_exact(width) {
      source.clear();
      source.extend(row.iter().map(|pixel| pixel.map(f32::from)));
      across.extend(columns.iter().map(|contributions| {
        let mut sums: [f32; 4] = [0.0; 4];

        for contribution in contributions {
          Self::add_weighted(&mut sums, &source[contribution.pixel], contribution.weight);
        }

        Self::get_pixel(&sums).map(f32::from)
      }));
    }

    let mut sums: Vec<[f32; 4]> = vec![[0.0; 4]; to_width];
    let mut result: Vec<[u8; 4]> = vec![[0; 4]; to_width];

    for contributions in self.get_contributions(height, to_height) {
      sums.fill([0.0; 4]);

      for Contribution { pixel, weight } in contributions {
        for (sums, source) in sums.iter_mut().zip(&across[pixel * to_width..(pixel + 1) * to_width]) {
          Self::add_weighted(sums, source, weight);
        }
      }

      for (pixel, sums) in result.iter_mut().zip(&sums) {
        *pixel = Self::get_pixel(sums);
      }

      visit(&result)?;
    }

    ControlFlow::Continue(())
  }

  /// The filter's reach, in source pixels at full scale.
  fn get_support(&self) -> f32 {
    match self {
      Self::Cubic => 1.0,
      Self::Lanczos3 => 3.0,
    }
  }

  fn get_weight(&self, t: f32) -> f32 {
    let t: f32 = t.abs();

    match self {
      Self::Cubic => {
        if t < 1.0 {
          ((2.0 * f64::from(t) - 3.0) * f64::from(t) * f64::from(t) + 1.0) as f32
        } else {
          0.0
        }
      }
      Self::Lanczos3 => {
        if t < 3.0 {
          Self::sinc(t) * Self::sinc(t / 3.0)
        } else {
          0.0
        }
      }
    }
  }

  #[expect(
    clippy::approx_constant,
    reason = "the source's `3.1415926f`, a float below `PI`'s, which every weight is taken by"
  )]
  fn sinc(x: f32) -> f32 {
    let x: f32 = x * 3.141_592_6;

    if x != 0.0 { x.sin() / x } else { 1.0 }
  }

  /// Each output pixel's source pixels of some weight, and their weights, along a side of `from` pixels rescaled to
  /// `to`.
  fn get_contributions(&self, from: usize, to: usize) -> Vec<Vec<Contribution>> {
    let scale: f32 = to as f32 / from as f32;
    let support: f32 = self.get_support();
    let (width, divisor) = if scale < 1.0 {
      (support / scale, 1.0 / scale)
    } else {
      (support, 1.0)
    };

    (0..to)
      .map(|output| {
        let center: f32 = output as f32 / scale;
        let (left, right) = ((center - width).ceil() as i64, (center + width).floor() as i64);

        (left..=right)
          .map(|source| {
            let distance: f32 = center - source as f32;
            let weight: f32 = if scale < 1.0 {
              self.get_weight(distance / divisor) / divisor
            } else {
              self.get_weight(distance)
            };
            let from: i64 = i64::try_from(from).unwrap_or(i64::MAX);
            let mirrored: i64 = if source < 0 {
              -source
            } else if source >= from {
              (from - source) + from - 1
            } else {
              source
            };

            Contribution {
              // The source reads before its row where a far edge mirrors past the near one; the near edge here.
              pixel: mirrored.clamp(0, from - 1) as usize,
              weight,
            }
          })
          .filter(|contribution| contribution.weight != 0.0)
          .collect()
      })
      .collect()
  }

  /// Adds `source` by `weight` to `sums`, channel by channel.
  fn add_weighted(sums: &mut [f32; 4], source: &[f32; 4], weight: f32) {
    for (sum, channel) in sums.iter_mut().zip(source) {
      *sum += weight * channel;
    }
  }

  /// The output pixel of `sums`, each rounded and clamped to a byte, as a float's cast to one clamps.
  fn get_pixel(sums: &[f32; 4]) -> [u8; 4] {
    [
      (sums[0] + 0.5) as u8,
      (sums[1] + 0.5) as u8,
      (sums[2] + 0.5) as u8,
      (sums[3] + 0.5 + 0.5) as u8,
    ]
  }
}
