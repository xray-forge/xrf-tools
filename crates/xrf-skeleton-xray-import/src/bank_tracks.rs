use std::sync::Arc;

use xray_skeleton::{SkeletonBoneMotion, SkeletonMotionBank};
use xrf_error::XrfResult;
use xrf_skeleton::{ClipTrack, ClipTrackSource};

/// Keys of a motion bank as stored, decoded a motion at a time.
pub(crate) struct BankTracks {
  pub(crate) bank: Arc<SkeletonMotionBank>,
  /// Number of key runs in each motion.
  pub(crate) run_count: usize,
}

impl ClipTrackSource for BankTracks {
  fn read_tracks(&self, clip: usize) -> XrfResult<Vec<ClipTrack>> {
    let runs: Vec<SkeletonBoneMotion> = self.bank.motions[clip].payload.decode_bone_motions(self.run_count)?;

    Ok(
      runs
        .into_iter()
        .map(|run| ClipTrack {
          rotations: run.rotations,
          translations: run.translations,
          scales: Vec::new(),
        })
        .collect(),
    )
  }
}
