use crate::light::point::light_color::LightColor;

/// A rectangle of lightmap texels, `lm_layer` (`xrLC_Light/lm_layer.h`): each texel's light as `base_color` stores it
/// ([`LightColor::get_stored`]) and its marker, 0 for a texel nothing has reached, 255 for one a face lit, and less for
/// one a border ring filled, the further out the less.
#[derive(Clone, Debug, PartialEq)]
pub struct LightmapLayer {
  pub width: u32,
  pub height: u32,
  pub surface: Vec<LightColor>,
  pub marker: Vec<u8>,
}

impl LightmapLayer {
  /// A marker of a texel a face lit.
  pub const LIT: u8 = 255;

  /// The least marker a texel a chart takes on a page has, `254 - BORDER`: its lit texels and two rings.
  pub(crate) const TAKEN: u8 = 253;

  /// A layer `width` by `height` of no light, nothing marked.
  pub fn new(width: u32, height: u32) -> Self {
    let count: usize = (width * height) as usize;

    Self {
      width,
      height,
      surface: vec![LightColor::default(); count],
      marker: vec![0; count],
    }
  }

  /// A layer `width` by `height` every texel of `color`, lit.
  pub(crate) fn filled(width: u32, height: u32, color: LightColor) -> Self {
    let count: usize = (width * height) as usize;

    Self {
      width,
      height,
      surface: vec![color; count],
      marker: vec![Self::LIT; count],
    }
  }

  /// `ApplyBorders` from 254 down to `last`, at least 1: for each reference in turn, every unreached texel with a
  /// neighbour, beside or across a corner, marked above it takes those neighbours' mean stored light and the reference
  /// as its marker, all at once as the source's scan works out to.
  ///
  /// The source scans the whole layer for each reference. This keeps the unreached texels beside a marked one, so a
  /// ring costs its own length. A texel a ring reaches is marked the reference, not above it, so it feeds no other of
  /// its ring and the order within one changes nothing.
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

  /// The mean stored light of `texel`'s neighbours marked above `reference`, none without one.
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

  /// The texels beside `texel` or across a corner from it, row by row.
  fn get_neighbours(&self, texel: usize) -> impl Iterator<Item = usize> + use<> {
    let (width, height) = (self.width as usize, self.height as usize);
    let (x, y) = (texel % width, texel / width);

    (y.saturating_sub(1)..(y + 2).min(height))
      .flat_map(move |row| (x.saturating_sub(1)..(x + 2).min(width)).map(move |column| row * width + column))
      .filter(move |neighbour| *neighbour != texel)
  }

  /// `lm_layer::Pack`: each texel's static light and sun as bytes, red, green, blue and sun.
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

  /// `lm_layer::Pack_hemi`: each texel's sun in every colour and its hemisphere in alpha, as bytes.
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

  /// The texel at `x`, `y`.
  pub fn get_index(&self, x: u32, y: u32) -> usize {
    (y * self.width + x) as usize
  }
}
