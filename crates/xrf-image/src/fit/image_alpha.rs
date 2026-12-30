/// Meaning of an image's alpha, which decides how its pixels are averaged.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ImageAlpha {
  /// Coverage of a pixel, as in an icon; a transparent pixel adds no colour.
  Coverage,
  /// Separate value beside the colour, as in a bump map; every channel is averaged by itself.
  Data,
}
