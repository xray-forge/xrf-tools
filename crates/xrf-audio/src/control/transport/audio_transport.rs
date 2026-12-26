use std::sync::Arc;
use std::time::Duration;

use xrf_audio_scene::AudioBus;
use xrf_error::{XrfError, XrfResult};

use crate::control::audio_play::AudioPlay;
use crate::control::engine::audio_engine::AudioEngine;
use crate::control::transport::audio_transport_playback::AudioTransportPlayback;
use crate::control::transport::audio_transport_state::AudioTransportState;
use crate::decode::sound_decoder::SoundDecoder;
use crate::decode::sound_format::SoundFormat;
use crate::decode::stream::sound_stream::SoundStream;
use crate::decode::stream::sound_stream_start::SoundStreamStart;
use crate::decode::stream::stream_control::StreamControl;
use crate::voice::audio_voice_id::AudioVoiceId;
use crate::voice::playback::audio_voice_state::AudioVoiceState;
use crate::voice::voice_source::VoiceSource;

/// One sound that plays, pauses, seeks and stops like a media element.
///
/// Each play streams from the transport's position; a pause or a seek ends that voice and remembers the frame.
pub struct AudioTransport {
  bytes: Arc<[u8]>,
  bus: AudioBus,
  format: SoundFormat,
  is_looped: bool,
  place: TransportPlace,
  failure: Option<String>,
}

/// Position of a transport, with its voice while it plays.
enum TransportPlace {
  /// No voice; the next play starts from `frame`.
  Held {
    frame: u64,
    playback: AudioTransportPlayback,
  },
  Playing {
    voice: AudioVoiceId,
    control: StreamControl,
  },
}

impl AudioTransport {
  /// Opens the sound in `bytes` as a transport on `bus`, stopped at its start.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are not a sound [`SoundDecoder`] opens.
  pub fn open(bytes: Arc<[u8]>, bus: AudioBus) -> XrfResult<Self> {
    let format: SoundFormat = SoundDecoder::open(Arc::clone(&bytes))?.get_format();

    Ok(Self {
      bytes,
      bus,
      format,
      is_looped: false,
      place: TransportPlace::Held {
        frame: 0,
        playback: AudioTransportPlayback::Stopped,
      },
      failure: None,
    })
  }

  /// Returns the encoded sound, for example to read its waveform.
  pub fn get_bytes(&self) -> &Arc<[u8]> {
    &self.bytes
  }

  /// Plays from the transport's position, or from the start once it has ended; a playing transport is left alone.
  ///
  /// # Errors
  ///
  /// Returns an error when the sound cannot be streamed or the engine refuses the voice; the position stays, and the
  /// state carries the failure.
  pub fn play(&mut self, engine: &mut AudioEngine) -> XrfResult<()> {
    self.follow(engine);

    match self.place {
      TransportPlace::Playing { .. } => Ok(()),
      TransportPlace::Held {
        playback: AudioTransportPlayback::Ended,
        ..
      } => self.start(engine, 0),
      TransportPlace::Held { frame, .. } => self.start(engine, frame),
    }
  }

  /// Pauses at the current position.
  ///
  /// # Errors
  ///
  /// Returns an error when the engine refuses to stop the voice.
  pub fn pause(&mut self, engine: &mut AudioEngine) -> XrfResult<()> {
    self.follow(engine);

    if let TransportPlace::Playing { voice, .. } = self.place {
      let frame: u64 = engine.get_playback(voice).frame;

      self.end_voice(engine, voice)?;
      self.place = TransportPlace::Held {
        frame,
        playback: AudioTransportPlayback::Paused,
      };
    }

    Ok(())
  }

  /// Stops and returns to the start.
  ///
  /// # Errors
  ///
  /// Returns an error when the engine refuses to stop the voice.
  pub fn stop(&mut self, engine: &mut AudioEngine) -> XrfResult<()> {
    if let TransportPlace::Playing { voice, .. } = self.place {
      self.end_voice(engine, voice)?;
    }

    self.place = TransportPlace::Held {
      frame: 0,
      playback: AudioTransportPlayback::Stopped,
    };

    Ok(())
  }

  /// Moves to `position`, clamped to the sound. A playing transport plays on from there; any other pauses there.
  ///
  /// # Errors
  ///
  /// Returns an error when the engine refuses to stop the voice, or the sound cannot be streamed from there.
  pub fn seek(&mut self, engine: &mut AudioEngine, position: Duration) -> XrfResult<()> {
    let frame: u64 = self.format.to_frame(position);

    self.follow(engine);

    match self.place {
      TransportPlace::Playing { voice, .. } => {
        self.end_voice(engine, voice)?;
        // Held at the new frame first, so when the engine refuses the restart, the transport stays paused there instead
        // of following the stopped voice to its end.
        self.place = TransportPlace::Held {
          frame,
          playback: AudioTransportPlayback::Paused,
        };
        self.start(engine, frame)
      }
      TransportPlace::Held { .. } => {
        self.place = TransportPlace::Held {
          frame,
          playback: AudioTransportPlayback::Paused,
        };

        Ok(())
      }
    }
  }

  /// Sets whether the sound repeats at its end; a playing stream takes it from its next pass on.
  pub fn set_looped(&mut self, is_looped: bool) {
    self.is_looped = is_looped;

    if let TransportPlace::Playing { control, .. } = &self.place {
      control.set_looped(is_looped);
    }
  }

  /// Returns the transport's state, first accounting for a voice that has ended.
  pub fn describe(&mut self, engine: &AudioEngine) -> AudioTransportState {
    self.follow(engine);

    let playback: AudioTransportPlayback = match &self.place {
      TransportPlace::Playing { .. } => AudioTransportPlayback::Playing,
      TransportPlace::Held { playback, .. } => *playback,
    };
    let frame: u64 = match &self.place {
      TransportPlace::Playing { voice, .. } => engine.get_playback(*voice).frame,
      TransportPlace::Held { frame, .. } => *frame,
    };

    AudioTransportState {
      playback,
      position: self.format.to_duration(frame),
      duration: self.format.get_duration(),
      is_looped: self.is_looped,
      failure: self.failure.clone(),
    }
  }

  fn start(&mut self, engine: &mut AudioEngine, frame: u64) -> XrfResult<()> {
    let start: SoundStreamStart = SoundStreamStart {
      frame,
      is_looped: self.is_looped,
    };
    let reader = SoundStream::start(Arc::clone(&self.bytes), self.format, start).inspect_err(|error| {
      self.failure = Some(error.to_string());
    })?;
    let control: StreamControl = reader.get_control();

    match engine.play(AudioPlay::new(VoiceSource::Streamed(reader), self.bus)) {
      Ok(voice) => {
        self.place = TransportPlace::Playing { voice, control };
        self.failure = None;

        Ok(())
      }
      Err(refusal) => {
        self.failure = Some(format!("Could not play: {refusal}"));

        Err(XrfError::internal(format!("Could not play the sound: {refusal}")))
      }
    }
  }

  fn end_voice(&mut self, engine: &mut AudioEngine, voice: AudioVoiceId) -> XrfResult<()> {
    engine
      .stop(voice)
      .map_err(|refusal| XrfError::internal(format!("Could not stop the sound: {refusal}")))
  }

  /// Updates the transport when its voice played to the end or its stream failed.
  fn follow(&mut self, engine: &AudioEngine) {
    let TransportPlace::Playing { voice, control } = &self.place else {
      return;
    };

    if engine.get_playback(*voice).state != AudioVoiceState::Ended {
      return;
    }

    self.failure = control.get_failure();
    self.place = TransportPlace::Held {
      frame: self.format.frames_count,
      playback: AudioTransportPlayback::Ended,
    };
  }
}
