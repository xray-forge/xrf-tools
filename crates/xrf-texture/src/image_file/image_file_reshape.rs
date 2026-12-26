/// Difference in shape between a texture file about to be written and the one it replaces.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImageFileReshape {
  /// The replaced file could not be read, so its shape is unknown.
  Unreadable { reason: String },
  /// The replaced file has another size or mip chain, given here.
  Reshaped {
    width: u32,
    height: u32,
    mipmap_levels: u32,
  },
}
