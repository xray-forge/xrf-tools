use std::ops::RangeInclusive;

use xrf_renderer_core::UploadContext;
use xrf_streaming::{LoadNode, LoadPriority, LoadWorkers};

/// Freeing of the staging buffers a level's load left idle, on a loader thread once the level is ready and shown.
///
/// A frame that makes GPU resources waits while one is freed. The first frames drawn of a ready level make many, so it
/// starts after them, and a view settles no cut until it is done, so a host's cover hides it.
#[derive(Default)]
pub(crate) struct LevelStagingTrim {
  /// Frames the ready level was shown.
  frames: u32,
  /// The trim running on a loader thread.
  trim: Option<LoadNode<()>>,
}

impl LevelStagingTrim {
  /// Frames of the ready level in which it frees. They reach past the first trim, since the last buffers fall
  /// idle only when the GPU has copied them.
  const SPAN: RangeInclusive<u32> = 6..=64;

  /// Counts a shown frame of the ready level and frees on `workers` what `uploads` holds beyond the needs of play.
  pub(crate) fn advance(&mut self, workers: &LoadWorkers, uploads: &UploadContext) {
    self.frames = self.frames.saturating_add(1);
    self.trim.take_if(|trim| !trim.is_pending());

    if Self::SPAN.contains(&self.frames) && self.trim.is_none() && uploads.is_trimmable() {
      let uploads: UploadContext = uploads.clone();

      self.trim = Some(workers.launch(LoadPriority::Normal, "trim staging", &[], move || uploads.trim()));
    }
  }

  /// Returns whether it has started and nothing is being freed.
  pub(crate) fn is_done(&self) -> bool {
    self.frames >= *Self::SPAN.start() && self.trim.is_none()
  }
}
