use crate::light::point::light_color::LightColor;

/// Rectangle of lightmap texels, `lm_layer` (`xrLC_Light/lm_layer.h`).
///
/// Each texel has its light as `base_color` stores it ([`LightColor::get_stored`]) and a marker: 0 when unreached, 255
/// when a face lit it, and less with each border ring outwards.
#[derive(Clone, Debug, PartialEq)]
pub struct LightmapLayer {
  pub width: u32,
  pub height: u32,
  pub surface: Vec<LightColor>,
  pub marker: Vec<u8>,
}

impl LightmapLayer {
  /// Marker of a texel lit by a face.
  pub const LIT: u8 = 255;

  /// Least marker of the texels a chart takes on a page, `254 - BORDER`: its lit texels and two rings.
  pub(crate) const TAKEN: u8 = 253;

  /// Creates an unlit layer with nothing marked.
  pub fn new(width: u32, height: u32) -> Self {
    let count: usize = (width * height) as usize;

    Self {
      width,
      height,
      surface: vec![LightColor::default(); count],
      marker: vec![0; count],
    }
  }

  /// Creates a layer with every texel lit in `color`.
  pub(crate) fn filled(width: u32, height: u32, color: LightColor) -> Self {
    let count: usize = (width * height) as usize;

    Self {
      width,
      height,
      surface: vec![color; count],
      marker: vec![Self::LIT; count],
    }
  }

  /// Fills border rings with markers from 254 down to `last`, at least 1 (`ApplyBorders`).
  ///
  /// In each ring, every unreached texel with one of its eight neighbours marked above the ring takes the mean stored
  /// light of those neighbours. Texels of one ring do not feed each other, so their order changes nothing.
  ///
  /// Only unreached texels beside a marked one are visited, where the source scans the whole layer for each ring.
  pub fn fill_borders(&mut self, last: u8) {
    let mut is_waiting: Vec<bool> = vec![false; self.marker.len()];
    let mut waiting: Vec<usize> = (0..self.marker.len())
      .filter(|texel| {
        self.marker[*texel] == 0 && self.get_neighbours(*texel).any(|neighbour| self.marker[neighbour] != 0)
      })
      .collect();

    for texel in &waiting {
      is_waiting[*texel] = true;
    }

    for reference in (last.max(1)..=254).rev() {
      if waiting.is_empty() {
        break;
      }

      let mut reached: Vec<usize> = Vec::with_capacity(waiting.len());

      waiting.retain(|texel| {
        let Some(color) = self.get_border_light(*texel, reference) else {
          return true;
        };

        self.surface[*texel] = color;
        self.marker[*texel] = reference;
        reached.push(*texel);

        false
      });

      for neighbour in reached.iter().flat_map(|texel| self.get_neighbours(*texel)) {
        if self.marker[neighbour] == 0 && !is_waiting[neighbour] {
          is_waiting[neighbour] = true;
          waiting.push(neighbour);
        }
      }
    }
  }

  /// Returns the mean stored light of `texel`'s neighbours marked above `reference`, or `None` when it has none.
  fn get_border_light(&self, texel: usize, reference: u8) -> Option<LightColor> {
    let mut sum: LightColor = LightColor::default();
    let mut count: u32 = 0;

    for neighbour in self.get_neighbours(texel) {
      if self.marker[neighbour] > reference {
        let color: &LightColor = &self.surface[neighbour];

        sum = LightColor {
          rgb: sum.rgb + color.rgb,
          hemi: sum.hemi + color.hemi,
          sun: sum.sun + color.sun,
        };
        count += 1;
      }
    }

    (count > 0).then(|| sum.get_scaled(1.0 / count as f32).get_stored())
  }

  /// Returns the up to eight neighbours of `texel`, row by row.
  fn get_neighbours(&self, texel: usize) -> impl Iterator<Item = usize> + use<> {
    let (width, height) = (self.width as usize, self.height as usize);
    let (x, y) = (texel % width, texel / width);

    (y.saturating_sub(1)..(y + 2).min(height))
      .flat_map(move |row| (x.saturating_sub(1)..(x + 2).min(width)).map(move |column| row * width + column))
      .filter(move |neighbour| *neighbour != texel)
  }

  /// Returns each texel's static light and sun as RGBA bytes (`lm_layer::Pack`).
  pub fn get_packed(&self) -> Vec<[u8; 4]> {
    self
      .surface
      .iter()
      .map(|color| {
        [
          LightColor::get_byte(color.rgb.x),
          LightColor::get_byte(color.rgb.y),
          LightColor::get_byte(color.rgb.z),
          LightColor::get_byte(color.sun),
        ]
      })
      .collect()
  }

  /// Returns each texel's sun in every colour and hemisphere in alpha as bytes (`lm_layer::Pack_hemi`).
  pub(crate) fn get_packed_hemi(&self) -> Vec<[u8; 4]> {
    self
      .surface
      .iter()
      .map(|color| {
        let sun: u8 = LightColor::get_byte(color.sun);

        [sun, sun, sun, LightColor::get_byte(color.hemi)]
      })
      .collect()
  }

  /// Returns the index of the texel at `x`, `y`.
  pub fn get_index(&self, x: u32, y: u32) -> usize {
    (y * self.width + x) as usize
  }
}
