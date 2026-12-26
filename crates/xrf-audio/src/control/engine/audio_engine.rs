use std::sync::Arc;
use std::time::Duration;

use xrf_audio_scene::AudioBus;
use xrf_collections::rtrb::{Consumer, Producer};

use crate::acoustics::audio_acoustics::AudioAcoustics;
use crate::control::audio_error::AudioError;
use crate::control::audio_play::AudioPlay;
use crate::control::engine::engine_shared::EngineShared;
use crate::control::voice_slots::VoiceSlots;
use crate::mixer::meter::audio_mixer_meter::AudioMixerMeter;
use crate::mixer::mixer_command::MixerCommand;
use crate::mixer::reverb::reverb_parameters::ReverbParameters;
use crate::mixer::tap::audio_tap::AudioTap;
use crate::mixer::tap::mixer_tap::MixerTap;
use crate::voice::audio_voice_id::AudioVoiceId;
use crate::voice::playback::audio_voice_playback::AudioVoicePlayback;
use crate::voice::playback::audio_voice_state::AudioVoiceState;
use crate::voice::shared::voice_parameters::VoiceParameters;
use crate::voice::shared::voice_spatial_parameters::VoiceSpatialParameters;
use crate::voice::shared::voice_status::VoiceStatus;
use crate::voice::voice::Voice;
use crate::voice::voice_spatial::VoiceSpatial;

/// Control side of the audio, which starts, steers and stops voices on the mixer made with it
/// ([`crate::AudioEngineParts::new`]).
///
/// One thread at a time uses it, and it never waits on the audio thread.
pub struct AudioEngine {
  commands: Producer<MixerCommand>,
  retired: Consumer<Box<Voice>>,
  /// Taps returned by the mixer, freed here.
  retired_taps: Consumer<Box<MixerTap>>,
  parameters: Arc<[VoiceParameters]>,
  statuses: Arc<[VoiceStatus]>,
  slots: VoiceSlots,
  /// First frame of the voice in each slot, reported until the audio thread takes the voice up.
  start_frames: Box<[u64]>,
  meter: AudioMixerMeter,
  acoustics: AudioAcoustics,
  /// Decay times of the listener's reverb, shared with the mixer.
  reverb: Arc<ReverbParameters>,
  /// Released voices whose stop did not fit the command ring, retried on every call.
  letting_go: Vec<AudioVoiceId>,
  /// Taps sent to the mixer and not yet returned.
  taps_out: usize,
}

/// Effects of a new spatial voice and their first parameters.
struct SpatialStart<'a> {
  spatial: Box<VoiceSpatial>,
  parameters: &'a VoiceSpatialParameters,
}

impl AudioEngine {
  /// Most taps the mixer may hold or be returning at once, which is the capacity of the return ring.
  pub(crate) const TAPS_MOST: usize = 2;

  /// Creates an engine whose World and Ambience voices together hold at most `world_voices_count` of the pool.
  pub(crate) fn new(
    commands: Producer<MixerCommand>,
    retired: Consumer<Box<Voice>>,
    retired_taps: Consumer<Box<MixerTap>>,
    shared: EngineShared,
    world_voices_count: usize,
  ) -> Self {
    let EngineShared {
      parameters,
      statuses,
      meter,
      acoustics,
      reverb,
    } = shared;
    let slots: VoiceSlots = VoiceSlots::new(statuses.len(), world_voices_count);
    let start_frames: Box<[u64]> = vec![0; statuses.len()].into_boxed_slice();

    Self {
      commands,
      retired,
      retired_taps,
      parameters,
      statuses,
      slots,
      start_frames,
      meter,
      acoustics,
      reverb,
      letting_go: Vec::new(),
      taps_out: 0,
    }
  }

  /// Returns the mixer's clock and load.
  pub fn get_meter(&self) -> &AudioMixerMeter {
    &self.meter
  }

  /// Returns the acoustics of the spatial voices.
  pub fn get_acoustics(&self) -> &AudioAcoustics {
    &self.acoustics
  }

  /// Starts a voice, which the audio thread takes up with the next block.
  ///
  /// # Errors
  ///
  /// Returns an [`AudioError`] and drops the source when every slot plays, the World and Ambience buses hold every
  /// voice they may, or the command ring is full.
  pub fn play(&mut self, play: AudioPlay) -> Result<AudioVoiceId, AudioError> {
    self.start(play, None)
  }

  /// Starts a voice placed by the acoustics through `spatial`, with `parameters` until they are set again.
  ///
  /// # Errors
  ///
  /// Returns an error for the same reasons as [`Self::play`].
  pub(crate) fn play_spatial(
    &mut self,
    play: AudioPlay,
    spatial: Box<VoiceSpatial>,
    parameters: &VoiceSpatialParameters,
  ) -> Result<AudioVoiceId, AudioError> {
    self.start(play, Some(SpatialStart { spatial, parameters }))
  }

  /// Sets the acoustics parameters of a spatial voice from its next block; an ended voice is ignored.
  pub(crate) fn set_voice_spatial(&mut self, voice: AudioVoiceId, parameters: &VoiceSpatialParameters) {
    if let Some(block) = self.get_parameters(voice) {
      block.set_spatial(parameters);
    }
  }

  /// Sets the decay time of the listener's reverb in each band, in seconds; zeros silence it.
  pub(crate) fn set_reverb_times(&self, times: [f32; 3]) {
    self.reverb.set_times(times);
  }

  fn start(&mut self, play: AudioPlay, spatial: Option<SpatialStart<'_>>) -> Result<AudioVoiceId, AudioError> {
    self.collect();

    let id: AudioVoiceId = self.slots.take(Self::is_capped(play.bus))?;
    let parameters: &VoiceParameters = &self.parameters[id.slot as usize];

    // The slot is free, so no voice reads its block until this one starts.
    parameters.set_gain(play.gain);
    parameters.set_rate(play.rate);
    parameters.set_pan(play.pan);
    self.start_frames[id.slot as usize] = play.source.get_start_frame();

    let spatial: Option<Box<VoiceSpatial>> = spatial.map(|start| {
      parameters.set_spatial(start.parameters);

      start.spatial
    });
    let voice: Box<Voice> = Box::new(Voice::new(id, play.source, play.bus, spatial).starting_at(play.at));

    if self.commands.push(MixerCommand::Start(voice)).is_err() {
      self.slots.give_back(id);
      return Err(AudioError::CommandsFull);
    }

    Ok(id)
  }

  /// Returns whether a voice on `bus` counts against the World and Ambience cap. Music and previews do not, so they
  /// never wait for a sound of the scene to end.
  fn is_capped(bus: AudioBus) -> bool {
    match bus {
      AudioBus::World | AudioBus::Ambience => true,
      AudioBus::Music | AudioBus::Previews => false,
    }
  }

  /// Fades the voice out and ends it; an ended voice is ignored.
  ///
  /// # Errors
  ///
  /// Returns [`AudioError::CommandsFull`] when the command ring is full.
  pub fn stop(&mut self, voice: AudioVoiceId) -> Result<(), AudioError> {
    self.send(MixerCommand::Stop(voice))
  }

  /// Stops a voice its owner no longer holds. If the command ring is full, every later call retries the stop, so a
  /// looped voice never plays on without an owner.
  pub fn let_go(&mut self, voice: AudioVoiceId) {
    if self.stop(voice).is_err() {
      self.letting_go.push(voice);
    }
  }

  /// Fades the voice out and holds its position.
  ///
  /// # Errors
  ///
  /// Returns [`AudioError::CommandsFull`] when the command ring is full.
  pub fn pause(&mut self, voice: AudioVoiceId) -> Result<(), AudioError> {
    self.send(MixerCommand::Pause(voice))
  }

  /// Fades a paused voice back in where it stopped.
  ///
  /// # Errors
  ///
  /// Returns [`AudioError::CommandsFull`] when the command ring is full.
  pub fn resume(&mut self, voice: AudioVoiceId) -> Result<(), AudioError> {
    self.send(MixerCommand::Resume(voice))
  }

  /// Sets the voice's linear gain from the next block. A negative or non-finite gain is silence; an ended voice is
  /// ignored.
  pub fn set_voice_gain(&mut self, voice: AudioVoiceId, gain: f32) {
    if let Some(parameters) = self.get_parameters(voice) {
      parameters.set_gain(gain);
    }
  }

  /// Sets the voice's left and right gains from the next block; an ended voice is ignored.
  pub fn set_voice_pan(&mut self, voice: AudioVoiceId, pan: [f32; 2]) {
    if let Some(parameters) = self.get_parameters(voice) {
      parameters.set_pan(pan);
    }
  }

  /// Sets the voice's playback speed from the next block, 1 for the source's own rate. A value that is not above zero
  /// plays at 1; an ended voice is ignored.
  pub fn set_voice_rate(&mut self, voice: AudioVoiceId, rate: f32) {
    if let Some(parameters) = self.get_parameters(voice) {
      parameters.set_rate(rate);
    }
  }

  /// Sets the bus's linear gain.
  ///
  /// # Errors
  ///
  /// Returns [`AudioError::CommandsFull`] when the command ring is full.
  pub fn set_bus_gain(&mut self, bus: AudioBus, gain: f32) -> Result<(), AudioError> {
    self.send(MixerCommand::SetBusGain { bus, gain })
  }

  /// Sets the linear gain of the whole mix.
  ///
  /// # Errors
  ///
  /// Returns [`AudioError::CommandsFull`] when the command ring is full.
  pub fn set_master_gain(&mut self, gain: f32) -> Result<(), AudioError> {
    self.send(MixerCommand::SetMasterGain(gain))
  }

  /// Returns the state and position of the voice; one whose slot was freed has ended.
  ///
  /// The slot is checked first, since only this side reuses it, so the report read cannot belong to another voice.
  pub fn get_playback(&self, voice: AudioVoiceId) -> AudioVoicePlayback {
    if !self.slots.is_current(voice) {
      return AudioVoicePlayback {
        state: AudioVoiceState::Ended,
        frame: 0,
      };
    }

    self
      .statuses
      .get(voice.slot as usize)
      .and_then(|status| status.read(voice.generation))
      .unwrap_or_else(|| AudioVoicePlayback {
        state: AudioVoiceState::Starting,
        frame: self.start_frames[voice.slot as usize],
      })
  }

  /// Returns the number of voices playing or waiting to start, out of [`Self::get_voices_count`].
  pub fn get_playing_count(&self) -> usize {
    self.slots.get_playing_count()
  }

  pub fn get_voices_count(&self) -> usize {
    self.slots.get_count()
  }

  /// Taps the mix after the reverb and before the master from the next block on, replacing any earlier tap. The ring
  /// holds `length` of the mix.
  ///
  /// # Errors
  ///
  /// Returns an error when the command ring is full, or `Self::TAPS_MOST` taps are still out, since the ring that
  /// returns them must never be full.
  pub fn open_tap(&mut self, length: Duration) -> Result<AudioTap, AudioError> {
    self.collect();

    if self.taps_out >= Self::TAPS_MOST {
      return Err(AudioError::TapsBusy);
    }

    let (tap, mixer_tap) = AudioTap::new(length, self.meter.get_rate());

    self.send(MixerCommand::SetTap(Box::new(mixer_tap)))?;
    self.taps_out += 1;

    Ok(tap)
  }

  /// Frees the voices and taps the mixer returned, and retries the stops of released voices.
  pub fn collect(&mut self) {
    while let Ok(voice) = self.retired.pop() {
      self.slots.give_back(voice.id);
    }

    while self.retired_taps.pop().is_ok() {
      self.taps_out = self.taps_out.saturating_sub(1);
    }

    let Self {
      letting_go,
      slots,
      commands,
      ..
    } = self;

    letting_go.retain(|voice| slots.is_current(*voice) && commands.push(MixerCommand::Stop(*voice)).is_err());
  }

  /// Returns the parameter block of `voice`, or `None` when its slot no longer holds it.
  fn get_parameters(&mut self, voice: AudioVoiceId) -> Option<&VoiceParameters> {
    self.collect();

    self
      .slots
      .is_current(voice)
      .then(|| &self.parameters[voice.slot as usize])
  }

  fn send(&mut self, command: MixerCommand) -> Result<(), AudioError> {
    self.collect();
    self.commands.push(command).map_err(|_| AudioError::CommandsFull)
  }
}
