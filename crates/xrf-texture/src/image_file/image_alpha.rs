/// What the alpha of an image says, which decides how its pixels are averaged.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ImageAlpha {
  /// How much of a pixel the picture covers, as an icon's: what is transparent has no colour to lend.
  Coverage,
  /// A value of its own beside the colour, as a bump map's: every channel is averaged by itself.
  Data,
}
