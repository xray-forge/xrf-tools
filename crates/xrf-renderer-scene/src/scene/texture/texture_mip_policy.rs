/// Policy for the mips of a texture that stay on the GPU. Of all the requests for one texture, the greatest policy
/// holds.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum TextureMipPolicy {
  /// The mips the views need, within the texture quality's maximum size.
  Streamed,
  /// Every mip within the texture quality's maximum size.
  Limited,
  /// Every mip at any quality, for a texture spread over a whole level or packing many pictures.
  Unlimited,
}
