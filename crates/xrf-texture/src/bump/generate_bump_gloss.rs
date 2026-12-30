use xrf_image::RgbaImage;

/// Source of the pair's gloss, which the specular response is read from.
pub enum GenerateBumpGloss {
  /// Alpha of the height image, where the SDK's bump source has its gloss (`it_gloss_rev`).
  HeightAlpha,
  /// One value everywhere, for a surface without a gloss mask.
  Constant(f32),
  /// Separate mask, read as the average of its colour channels.
  Mask(RgbaImage),
}
