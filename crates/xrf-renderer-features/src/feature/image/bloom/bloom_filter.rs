/// Parameters of one blur of the separable bloom.
#[derive(Clone, Copy, Debug)]
pub(crate) struct BloomFilter {
  /// Whether it blurs across the target rather than down.
  pub is_across: bool,
  /// Radius of the blur across in texels.
  pub radius: f32,
  /// Sum of each kernel's weights.
  pub strength: f32,
  /// Height of the frame over its width, which scales the radius down.
  pub aspect: f32,
  /// Whether only the side behind is read, or both.
  pub is_one_sided: bool,
}
