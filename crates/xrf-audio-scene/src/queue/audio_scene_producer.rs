use xrf_collections::rtrb::{Consumer, Producer, RingBuffer};

use crate::audio_scene_frame::AudioSceneFrame;
use crate::queue::audio_scene_consumer::AudioSceneConsumer;

/// Host side of a scene on the audio's control thread. Frames go in through one ring and come back through another to
/// be refilled, so a warm scene allocates nothing.
///
/// Dropping it closes the scene, and its voices fade out.
pub struct AudioSceneProducer {
  frames: Producer<Box<AudioSceneFrame>>,
  spent: Consumer<Box<AudioSceneFrame>>,
}

impl AudioSceneProducer {
  /// Frames that can wait for the control thread; one more is refused.
  const FRAMES_COUNT: usize = 4;

  /// Capacity of the ring for returned frames, with room for the one the control thread holds.
  const SPENT_COUNT: usize = Self::FRAMES_COUNT + 2;

  /// Creates the two ends of a scene: the host's producer and the audio's consumer.
  pub fn open() -> (Self, AudioSceneConsumer) {
    let (frames, received) = RingBuffer::new(Self::FRAMES_COUNT);
    let (returned, spent) = RingBuffer::new(Self::SPENT_COUNT);

    (
      Self { frames, spent },
      AudioSceneConsumer {
        frames: received,
        spent: returned,
      },
    )
  }

  /// Sends the scene's latest frame.
  ///
  /// # Errors
  ///
  /// Returns the frame, to fill again next time, when the control thread has not taken the earlier ones.
  pub fn send(&mut self, frame: Box<AudioSceneFrame>) -> Result<(), Box<AudioSceneFrame>> {
    self
      .frames
      .push(frame)
      .map_err(|xrf_collections::rtrb::PushError::Full(frame)| frame)
  }

  /// Returns a frame the control thread is done with, or `None` when there is none.
  pub fn take_spent(&mut self) -> Option<Box<AudioSceneFrame>> {
    self.spent.pop().ok()
  }

  /// Returns whether the control thread dropped the scene, as it does when it shuts down.
  pub fn is_closed(&self) -> bool {
    self.frames.is_abandoned()
  }
}
