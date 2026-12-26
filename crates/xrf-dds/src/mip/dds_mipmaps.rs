use crate::mip::dds_mip_filter::DdsMipFilter;

/// Mip levels a texture is written with.
///
/// It replaces `image_dds::Mipmaps`, which describes that encoder's own generator and none of the X-Ray kernels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DdsMipmaps {
  /// Base level alone, as for UI sheets.
  Disabled,
  /// Full chain, reduced with one of the X-Ray converter's kernels.
  Filtered(DdsMipFilter),
}
