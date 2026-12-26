use xrf_collections::rtrb::{Consumer, Producer};

use crate::audio_scene_frame::AudioSceneFrame;

/// Audio side of an [`crate::AudioSceneProducer`]: takes the host's frames and returns them to be refilled.
pub struct AudioSceneConsumer {
  pub(crate) frames: Consumer<Box<AudioSceneFrame>>,
  pub(crate) spent: Producer<Box<AudioSceneFrame>>,
}

impl AudioSceneConsumer {
  /// Takes the oldest frame the host sent, or returns `None` when none waits.
  pub fn take(&mut self) -> Option<Box<AudioSceneFrame>> {
    self.frames.pop().ok()
  }

  /// Returns a frame to the host for refilling; one without room in the ring is dropped.
  pub fn give_back(&mut self, frame: Box<AudioSceneFrame>) {
    let _ = self.spent.push(frame);
  }

  /// Returns whether the host dropped the producer and no sent frame waits.
  pub fn is_closed(&self) -> bool {
    self.frames.is_abandoned() && self.frames.is_empty()
  }
}
