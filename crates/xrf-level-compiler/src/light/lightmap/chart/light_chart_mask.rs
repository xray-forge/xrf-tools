use crate::light::lightmap::chart::lightmap_orientation::LightmapOrientation;
use crate::light::lightmap::lit::lightmap_layer::LightmapLayer;

/// Texels a lit chart takes on a page, as xrLC places and copies it (`_rect_place`, `blit`).
///
/// They are the texels marked at least [`LightmapLayer::TAKEN`], kept as the span from first to last texel of each row
/// and column.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LightChartMask {
  /// Width of the rectangle in texels, borders included.
  pub(crate) width: u32,
  pub(crate) height: u32,
  /// First and last taken texel of each row, `None` for an empty row.
  pub(crate) rows: Vec<Option<(u32, u32)>>,
  /// First and last taken texel of each column, the rows of the mask laid crosswise.
  pub(crate) columns: Vec<Option<(u32, u32)>>,
}

impl LightChartMask {
  /// Creates the mask of a bordered layer.
  pub(crate) fn of(layer: &LightmapLayer) -> Self {
    let (width, height) = (layer.width, layer.height);
    let is_taken = |x: u32, y: u32| layer.marker[layer.get_index(x, y)] >= LightmapLayer::TAKEN;
    let span = |taken: &mut dyn Iterator<Item = (u32, bool)>| {
      taken
        .filter(|(_, is_taken)| *is_taken)
        .fold(None, |span: Option<(u32, u32)>, (at, _)| {
          Some(span.map_or((at, at), |(first, _)| (first, at)))
        })
    };

    Self {
      width,
      height,
      rows: (0..height)
        .map(|y| span(&mut (0..width).map(|x| (x, is_taken(x, y)))))
        .collect(),
      columns: (0..width)
        .map(|x| span(&mut (0..height).map(|y| (y, is_taken(x, y)))))
        .collect(),
    }
  }

  /// Returns the area of the rectangle in texels, `Area`.
  pub(crate) fn get_area(&self) -> u32 {
    self.width * self.height
  }

  /// Returns the row spans of the mask in `orientation`.
  pub(crate) fn get_rows(&self, orientation: LightmapOrientation) -> &[Option<(u32, u32)>] {
    match orientation {
      LightmapOrientation::Upright => &self.rows,
      LightmapOrientation::Crosswise => &self.columns,
    }
  }
}
