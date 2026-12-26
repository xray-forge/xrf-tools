use std::sync::Arc;
use std::thread;
use std::time::Duration;

use xrf_collections::rtrb::RingBuffer;
use xrf_error::{XrfError, XrfResult};

use crate::decode::sound_format::SoundFormat;
use crate::decode::stream::sound_stream_start::SoundStreamStart;
use crate::decode::stream::stream_pump::StreamPump;
use crate::decode::stream::stream_pump_state::StreamPumpState;
use crate::decode::stream::stream_reader::StreamReader;
use crate::decode::stream::stream_shared::StreamShared;

/// Streaming of a long sound: a [`StreamPump`] decodes ahead into a ring the voice reads, so the sound is never held
/// whole.
pub struct SoundStream;

impl SoundStream {
  /// Samples the ring holds: about 0.7 s of stereo at 48 kHz, to cover a busy decoder thread.
  const RING_SAMPLES: usize = 1 << 16;

  /// Pause of the decoder thread while the ring is full.
  const FULL_WAIT: Duration = Duration::from_millis(2);

  /// Starts decoding the sound in `bytes`, of `format`, from `start.frame` on its own thread, and returns the reader
  /// for the voice that plays it.
  ///
  /// The thread also opens and seeks, so the caller never waits and the voice is silent until the first frames come. A
  /// sound that cannot be opened or sought, or is not of `format`, ends the stream, and
  /// [`crate::StreamControl::get_failure`] says why.
  ///
  /// # Errors
  ///
  /// Returns an error when the thread cannot start.
  pub fn start(bytes: Arc<[u8]>, format: SoundFormat, start: SoundStreamStart) -> XrfResult<StreamReader> {
    let (reader, mut pump) = Self::start_pumped(bytes, format, start);

    thread::Builder::new()
      .name(String::from("xrf-audio-stream"))
      .spawn(move || {
        while pump.fill() == StreamPumpState::Full {
          thread::sleep(Self::FULL_WAIT);
        }
      })
      .map_err(|error| XrfError::internal(format!("Could not start a sound stream: {error}")))?;

    Ok(reader)
  }

  /// Creates the same stream without a thread; the caller fills the ring with the returned pump.
  pub fn start_pumped(bytes: Arc<[u8]>, format: SoundFormat, start: SoundStreamStart) -> (StreamReader, StreamPump) {
    let frame: u64 = start.frame.min(format.frames_count);
    let shared: Arc<StreamShared> = Arc::new(StreamShared::new(format, start.is_looped));
    let (producer, consumer) = RingBuffer::new(Self::RING_SAMPLES);

    (
      StreamReader::new(consumer, Arc::clone(&shared), frame),
      StreamPump::new(bytes, frame, producer, shared),
    )
  }
}
