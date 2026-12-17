use xrf_math::Rect;

/// Decoded image: size in pixels and RGBA rows from the top, its alpha straight.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OverlayImage {
  pub width: u32,
  pub height: u32,
  pub rgba: Vec<u8>,
}

impl OverlayImage {
  /// Bytes a pixel takes.
  const CHANNELS: usize = 4;

  /// Copies the pixels of `rect` out; `None` where it does not lie wholly on the image.
  pub fn crop(&self, rect: &Rect<u32>) -> Option<Self> {
    if !rect.is_within(self.width, self.height) {
      return None;
    }

    let stride: usize = self.width as usize * Self::CHANNELS;
    let row: usize = rect.width as usize * Self::CHANNELS;
    let mut rgba: Vec<u8> = Vec::with_capacity(row * rect.height as usize);

    for line in rect.y..rect.get_bottom() {
      let start: usize = line as usize * stride + rect.x as usize * Self::CHANNELS;

      rgba.extend_from_slice(self.rgba.get(start..start + row)?);
    }

    Some(Self {
      width: rect.width,
      height: rect.height,
      rgba,
    })
  }

  /// The image at most `width` by `height` pixels, each the average of those it stands for, weighed by their alpha so
  /// what is transparent lends no colour. A side already as small is kept: an image is never enlarged.
  #[must_use]
  pub fn into_reduced(self, width: u32, height: u32) -> Self {
    let (width, height): (u32, u32) = (width.clamp(1, self.width.max(1)), height.clamp(1, self.height.max(1)));

    if (width, height) == (self.width, self.height) {
      return self;
    }

    let columns: Vec<Vec<(usize, f32)>> = Self::share(self.width, width);
    let rows: Vec<Vec<(usize, f32)>> = Self::share(self.height, height);
    let mut rgba: Vec<u8> = Vec::with_capacity(width as usize * height as usize * Self::CHANNELS);

    for row in &rows {
      for column in &columns {
        rgba.extend_from_slice(&self.average(column, row));
      }
    }

    Self { width, height, rgba }
  }

  /// The colour the pixels of `columns` and `rows` average to, each counted by its shares.
  fn average(&self, columns: &[(usize, f32)], rows: &[(usize, f32)]) -> [u8; Self::CHANNELS] {
    let mut colour: [f32; 3] = [0.0; 3];
    let mut alpha: f32 = 0.0;
    let mut total: f32 = 0.0;

    for (row, row_share) in rows {
      for (column, column_share) in columns {
        let start: usize = (row * self.width as usize + column) * Self::CHANNELS;
        let Some([red, green, blue, opacity]) = self.rgba.get(start..start + Self::CHANNELS) else {
          continue;
        };
        let share: f32 = row_share * column_share;
        let weight: f32 = share * f32::from(*opacity);

        for (sum, channel) in colour.iter_mut().zip([red, green, blue]) {
          *sum += weight * f32::from(*channel);
        }

        alpha += weight;
        total += share;
      }
    }

    if alpha <= 0.0 || total <= 0.0 {
      return [0; Self::CHANNELS];
    }

    let [red, green, blue]: [u8; 3] = colour.map(|sum| (sum / alpha).round() as u8);

    [red, green, blue, (alpha / total).round() as u8]
  }

  /// For each of `to` pixels along a side, which of the side's `from` it stands for and how much of each.
  fn share(from: u32, to: u32) -> Vec<Vec<(usize, f32)>> {
    let step: f32 = from as f32 / to as f32;

    (0..to)
      .map(|index| {
        let start: f32 = index as f32 * step;
        let end: f32 = (start + step).min(from as f32);

        (start as usize..(end.ceil() as usize).min(from as usize))
          .map(|pixel| (pixel, end.min(pixel as f32 + 1.0) - start.max(pixel as f32)))
          .filter(|(_, share)| *share > 0.0)
          .collect()
      })
      .collect()
  }
}
