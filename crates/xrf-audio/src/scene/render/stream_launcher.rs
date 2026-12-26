use std::sync::Arc;

use xrf_error::XrfResult;

use crate::decode::sound_format::SoundFormat;
use crate::decode::stream::sound_stream::SoundStream;
use crate::decode::stream::sound_stream_start::SoundStreamStart;
use crate::decode::stream::stream_pump::StreamPump;
use crate::decode::stream::stream_pump_state::StreamPumpState;
use crate::decode::stream::stream_reader::StreamReader;

/// Method the control thread runs a stream by: on a separate thread, or pumped inline by an offline session, so a
/// render with streams repeats exactly.
pub(crate) enum StreamLauncher {
  Threads,
  Pumped(Vec<StreamPump>),
}

impl StreamLauncher {
  pub(crate) fn start(
    &mut self,
    bytes: Arc<[u8]>,
    format: SoundFormat,
    start: SoundStreamStart,
  ) -> XrfResult<StreamReader> {
    match self {
      Self::Threads => SoundStream::start(bytes, format, start),
      Self::Pumped(pumps) => {
        let (reader, pump) = SoundStream::start_pumped(bytes, format, start);

        pumps.push(pump);

        Ok(reader)
      }
    }
  }

  /// Fills the ring of every pumped stream, and drops those that are done.
  pub(crate) fn pump(&mut self) {
    if let Self::Pumped(pumps) = self {
      pumps.retain_mut(|pump| pump.fill() == StreamPumpState::Full);
    }
  }
}
