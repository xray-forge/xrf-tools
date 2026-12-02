use xrf_collections::rtrb::{Consumer, Producer, RingBuffer};

use crate::audio_scene_frame::AudioSceneFrame;
use crate::queue::audio_scene_consumer::AudioSceneConsumer;

/// The host's end of a scene on the audio's control thread: frames go in through one ring and come back through
/// another to be refilled, so a warm scene allocates nothing. Dropping it closes the scene, its voices fading out.
pub struct AudioSceneProducer {
  frames: Producer<Box<AudioSceneFrame>>,
  spent: Consumer<Box<AudioSceneFrame>>,
}

impl AudioSceneProducer {
  /// Frames that wait for the control thread; one more is refused.
  const FRAMES_COUNT: usize = 4;

  /// Frames on their way back; the control thread keeps one more for itself.
  const SPENT_COUNT: usize = Self::FRAMES_COUNT + 2;

  /// A scene's two ends: the host's, and the consumer the audio plays the scene from.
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
  /// Returns the frame, to fill again next time, when the control thread has not taken the ones before.
  pub fn send(&mut self, frame: Box<AudioSceneFrame>) -> Result<(), Box<AudioSceneFrame>> {
    self
      .frames
      .push(frame)
      .map_err(|xrf_collections::rtrb::PushError::Full(frame)| frame)
  }

  /// A frame the control thread is done with.
  pub fn take_spent(&mut self) -> Option<Box<AudioSceneFrame>> {
    self.spent.pop().ok()
  }

  /// Whether the control thread has let go of the scene, as it does when it shuts down.
  pub fn is_closed(&self) -> bool {
    self.frames.is_abandoned()
  }
}
