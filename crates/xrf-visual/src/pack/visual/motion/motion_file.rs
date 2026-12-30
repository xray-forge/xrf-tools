use std::sync::Arc;

use xray_omf::OmfFile;
use xray_skeleton::SkeletonMotionBank;
use xrf_error::XrfResult;
use xrf_skeleton_xray_import::XrayClipImport;

use crate::animation::animation_library::AnimationLibrary;

/// Animation file parsed once, both as it is stored, for posing a motion, and as the clips that skeletons play. The two
/// share the keys.
pub(crate) struct MotionFile {
  pub(crate) bank: Arc<SkeletonMotionBank>,
  pub(crate) library: Arc<AnimationLibrary>,
}

impl MotionFile {
  /// Reads the file from its bytes.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes do not parse.
  pub(crate) fn read_from_bytes(bytes: Vec<u8>) -> XrfResult<Self> {
    let bank: Arc<SkeletonMotionBank> = Arc::new(OmfFile::read_from_bytes(bytes)?.bank);

    Ok(Self {
      library: Arc::new(AnimationLibrary::new(XrayClipImport::read_bank(Arc::clone(&bank)))),
      bank,
    })
  }
}
