/// Parameters of one blur of the engine's bloom, `bloom_filter.ps`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct BloomFilter {
  /// Whether it blurs across the target rather than down.
  pub is_across: bool,
  /// Radius of the blur across in texels, `kernel_g`.
  pub radius: f32,
  /// Sum of the weights, `kernel_scale`.
  pub strength: f32,
  /// Height of the frame over its width, which scales the radius down.
  pub aspect: f32,
  /// Whether only the side behind is read, as in the extended engine's filter.
  pub is_one_sided: bool,
}
