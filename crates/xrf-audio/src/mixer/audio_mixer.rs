use std::sync::Arc;
use std::time::Instant;

use xrf_audio_scene::AudioBus;
use xrf_collections::rtrb::{Consumer, Producer};

use crate::acoustics::audio_acoustics::AudioAcoustics;
use crate::acoustics::effects::stereo_buffers::StereoBuffers;
use crate::control::engine::engine_shared::EngineShared;
use crate::mixer::gain_ramp::GainRamp;
use crate::mixer::meter::audio_mixer_meter::AudioMixerMeter;
use crate::mixer::mixer_command::MixerCommand;
use crate::mixer::peak_limiter::PeakLimiter;
use crate::mixer::reverb::mixer_reverb::MixerReverb;
use crate::mixer::reverb::reverb_parameters::ReverbParameters;
use crate::mixer::tap::mixer_tap::MixerTap;
use crate::voice::audio_voice_id::AudioVoiceId;
use crate::voice::playback::audio_voice_playback::AudioVoicePlayback;
use crate::voice::playback::audio_voice_state::AudioVoiceState;
use crate::voice::shared::voice_parameters::VoiceParameters;
use crate::voice::shared::voice_status::VoiceStatus;
use crate::voice::voice::Voice;

/// Audio thread's half of an engine: a fixed pool of voices mixed into buses, and the buses and the listener's reverb
/// into the master.
///
/// A tap takes the mix before the master, and a limiter then keeps the output within full scale.
pub struct AudioMixer {
  voices: Box<[Option<Box<Voice>>]>,
  commands: Consumer<MixerCommand>,
  retired: Producer<Box<Voice>>,
  /// Tap the mix goes into before the master; a released or replaced one returns through `retired_taps`.
  tap: Option<Box<MixerTap>>,
  retired_taps: Producer<Box<MixerTap>>,
  /// Controls of each slot, written by the control side.
  parameters: Arc<[VoiceParameters]>,
  /// Status of each slot, read by the control side.
  statuses: Arc<[VoiceStatus]>,
  buses: [GainRamp; AudioBus::COUNT],
  master: GainRamp,
  /// Keeps the master's output within full scale.
  limiter: PeakLimiter,
  /// One block of stereo pairs for each bus.
  bus_buffers: [Box<[f32]>; AudioBus::COUNT],
  /// One block of mono reverb sends for each bus, before the bus's gain.
  reverb_sends: [Box<[f32]>; AudioBus::COUNT],
  /// Reverb input of one block: every bus's sends at the bus's gain.
  reverb_input: Box<[f32]>,
  reverb: Option<Box<MixerReverb>>,
  /// Decay times of the reverb, written by the control side.
  reverb_parameters: Arc<ReverbParameters>,
  acoustics: AudioAcoustics,
  /// Scratch block a voice renders its source into before its bus.
  voice_block: Box<[f32]>,
  /// Last block rendered, in stereo pairs, from which device buffers are filled.
  block: Box<[f32]>,
  /// Frames of [`Self::block`] already written to a buffer.
  block_read: usize,
  /// Mixer frame the next block starts at, the clock voices start on.
  block_frame: u64,
  output_rate: u32,
  /// Frames a gain change takes.
  ramp_frames: u32,
  /// Frames a pause, resume or stop fades over.
  fade_frames: u32,
  meter: AudioMixerMeter,
}

impl AudioMixer {
  /// Frames mixed at a time; a longer device buffer is rendered in several blocks. It is a multiple of eight, since a
  /// voice is written to its bus eight frames at once.
  pub const BLOCK_FRAMES: usize = 256;

  /// Output rate before a device or an offline render sets its own, in frames a second.
  pub const DEFAULT_OUTPUT_RATE: u32 = 48_000;

  /// Seconds a volume change takes, short enough to follow a slider and long enough not to click.
  const RAMP_SECONDS: f64 = 0.010;

  /// Seconds a pause, resume or stop fades over.
  const FADE_SECONDS: f64 = 0.005;

  pub(crate) fn new(
    commands: Consumer<MixerCommand>,
    retired: Producer<Box<Voice>>,
    retired_taps: Producer<Box<MixerTap>>,
    shared: EngineShared,
  ) -> Self {
    let EngineShared {
      parameters,
      statuses,
      meter,
      acoustics,
      reverb: reverb_parameters,
    } = shared;
    let block = || vec![0.0; Self::BLOCK_FRAMES * 2].into_boxed_slice();
    let mut mixer: Self = Self {
      voices: (0..statuses.len()).map(|_| None).collect(),
      commands,
      retired,
      tap: None,
      retired_taps,
      parameters,
      statuses,
      buses: [GainRamp::new(1.0); AudioBus::COUNT],
      master: GainRamp::new(1.0),
      limiter: PeakLimiter::new(Self::DEFAULT_OUTPUT_RATE),
      bus_buffers: std::array::from_fn(|_| block()),
      reverb_sends: std::array::from_fn(|_| vec![0.0; Self::BLOCK_FRAMES].into_boxed_slice()),
      reverb_input: vec![0.0; Self::BLOCK_FRAMES].into_boxed_slice(),
      reverb: None,
      reverb_parameters,
      acoustics,
      voice_block: block(),
      block: block(),
      block_read: Self::BLOCK_FRAMES,
      block_frame: 0,
      output_rate: 0,
      ramp_frames: 0,
      fade_frames: 0,
      meter,
    };

    mixer.set_output_rate(Self::DEFAULT_OUTPUT_RATE);
    mixer
  }

  pub fn get_output_rate(&self) -> u32 {
    self.output_rate
  }

  /// Returns the rate each spatial voice's effects are tuned to, in slot order.
  #[cfg(all(test, feature = "steam-audio"))]
  pub(crate) fn get_spatial_rates(&self) -> Vec<u32> {
    self
      .voices
      .iter()
      .flatten()
      .filter_map(|voice| voice.get_spatial())
      .map(|spatial| spatial.get_rate())
      .collect()
  }

  /// Sets the output rate for the next block; a device sets it before it plays. A new rate rebuilds the reverb and
  /// every spatial voice's effects, and ends a tap's stream.
  pub fn set_output_rate(&mut self, rate: u32) {
    let rate: u32 = rate.max(1);

    if rate != self.output_rate || (self.reverb.is_none() && self.acoustics.is_running()) {
      self.reverb = MixerReverb::for_acoustics(&self.acoustics, rate);
    }

    if rate != self.output_rate {
      // todo: A spatial voice created at the old rate whose start reaches the mixer only after this keeps its old
      // effects. Refuse such a voice at take-up and have its scene create it again.
      for voice in self.voices.iter_mut().flatten() {
        voice.follow_rate(&self.acoustics, rate);
      }
    }

    if let Some(tap) = &self.tap {
      tap.follow_rate(rate);
    }

    self.output_rate = rate;
    self.meter.set_rate(self.output_rate);
    self.limiter.set_rate(self.output_rate);
    self.ramp_frames = Self::get_frames(Self::RAMP_SECONDS, self.output_rate);
    self.fade_frames = Self::get_frames(Self::FADE_SECONDS, self.output_rate);
  }

  /// Fills `out`, interleaved frames of `channels`, with the next frames of the mix. Channels past the first two get
  /// silence, and a single channel gets the two averaged.
  ///
  /// Commands and parameters are taken before each block, so a command waits at most [`Self::BLOCK_FRAMES`] frames
  /// however long the buffer is. Frames a buffer leaves of a block play at the start of the next buffer.
  pub fn render(&mut self, out: &mut [f32], channels: usize) {
    let started: Instant = Instant::now();
    let channels: usize = channels.max(1);
    let frames: usize = out.len() / channels;
    let mut written: usize = 0;

    while written < frames {
      if self.block_read == Self::BLOCK_FRAMES {
        self.take_commands();
        self.follow_parameters();
        self.render_block();
        self.block_read = 0;
        self.block_frame += Self::BLOCK_FRAMES as u64;
      }

      let count: usize = (Self::BLOCK_FRAMES - self.block_read).min(frames - written);
      let pairs: &[[f32; 2]] = &self.block.as_chunks::<2>().0[self.block_read..self.block_read + count];

      for (samples, [left, right]) in out[written * channels..(written + count) * channels]
        .chunks_exact_mut(channels)
        .zip(pairs)
      {
        if channels == 1 {
          samples[0] = (left + right) * 0.5;
        } else {
          samples[0] = *left;
          samples[1] = *right;
          samples[2..].fill(0.0);
        }
      }

      self.block_read += count;
      written += count;
    }

    let voices: u32 = self.report();
    let playing_for: f64 = frames as f64 / f64::from(self.output_rate);
    let load: f64 = if frames == 0 {
      0.0
    } else {
      started.elapsed().as_secs_f64() / playing_for
    };

    self.meter.record(frames as u64, load as f32, voices);
  }

  /// Returns the mixer's clock and load.
  pub fn get_meter(&self) -> &AudioMixerMeter {
    &self.meter
  }

  /// Renders the next block into [`Self::block`]: the voices into their buses, the buses and reverb sends at their
  /// gains, the reverb, the tap, then the master and its limiter.
  fn render_block(&mut self) {
    for buffer in &mut self.bus_buffers {
      buffer.fill(0.0);
    }

    for send in &mut self.reverb_sends {
      send.fill(0.0);
    }

    for slot in &mut self.voices {
      let Some(voice) = slot else {
        continue;
      };
      let bus: usize = voice.bus.get_index();

      if !voice.mix(
        &mut self.bus_buffers[bus],
        &mut self.reverb_sends[bus],
        &mut self.voice_block,
        self.output_rate,
      ) {
        Self::retire(slot, &mut self.retired, &self.statuses);
      }
    }

    self.reverb_input.fill(0.0);

    for (frame, pair) in self.block.as_chunks_mut::<2>().0.iter_mut().enumerate() {
      let mut left: f32 = 0.0;
      let mut right: f32 = 0.0;
      let mut sent: f32 = 0.0;

      for ((bus, buffer), send) in self.buses.iter_mut().zip(&self.bus_buffers).zip(&self.reverb_sends) {
        let gain: f32 = bus.next();

        left += buffer[frame * 2] * gain;
        right += buffer[frame * 2 + 1] * gain;
        sent += send[frame] * gain;
      }

      *pair = [left, right];
      self.reverb_input[frame] = sent;
    }

    if let Some(reverb) = self.reverb.as_deref_mut() {
      let StereoBuffers { left, right } = reverb.apply(self.reverb_parameters.get_times(), &self.reverb_input);

      for ((pair, left), right) in self.block.as_chunks_mut::<2>().0.iter_mut().zip(left).zip(right) {
        pair[0] += left;
        pair[1] += right;
      }
    }

    if let Some(tap) = self.tap.as_deref_mut() {
      tap.push(self.block_frame, &self.block);
    }

    for pair in self.block.as_chunks_mut::<2>().0 {
      let master: f32 = self.master.next();

      pair[0] *= master;
      pair[1] *= master;
    }

    self.limiter.apply(&mut self.block);
  }

  fn take_commands(&mut self) {
    let fade_frames: u32 = self.fade_frames;
    let ramp_frames: u32 = self.ramp_frames;

    while let Ok(command) = self.commands.pop() {
      match command {
        MixerCommand::Start(mut voice) => {
          let slot: usize = voice.id.slot as usize;

          voice.follow(&self.parameters[slot], 0);
          voice.take_up(self.block_frame, self.output_rate);
          self.statuses[slot].write(voice.id.generation, Self::get_playback(&voice));
          self.voices[slot] = Some(voice);
        }
        MixerCommand::Stop(id) => {
          if let Some(voice) = self.find_voice(id) {
            voice.stop(fade_frames);
          }
        }
        MixerCommand::Pause(id) => {
          if let Some(voice) = self.find_voice(id) {
            voice.pause(fade_frames);
          }
        }
        MixerCommand::Resume(id) => {
          if let Some(voice) = self.find_voice(id) {
            voice.resume(fade_frames);
          }
        }
        MixerCommand::SetBusGain { bus, gain } => self.buses[bus.get_index()].set_target(gain, ramp_frames),
        MixerCommand::SetMasterGain(gain) => self.master.set_target(gain, ramp_frames),
        MixerCommand::SetTap(tap) => {
          tap.start(self.output_rate);
          Self::retire_tap(self.tap.replace(tap), &mut self.retired_taps);
        }
      }
    }

    if self.tap.as_ref().is_some_and(|tap| tap.is_abandoned()) {
      Self::retire_tap(self.tap.take(), &mut self.retired_taps);
    }
  }

  /// Returns `tap` to the control side, which frees it.
  fn retire_tap(tap: Option<Box<MixerTap>>, retired: &mut Producer<Box<MixerTap>>) {
    // The control side never has more taps out than the ring holds (`AudioEngine::TAPS_MOST`), so the ring is never
    // full. If it were, a debug build stops here, and a release build leaks the tap rather than freeing it on this
    // thread.
    if let Some(tap) = tap
      && let Err(xrf_collections::rtrb::PushError::Full(tap)) = retired.push(tap)
    {
      debug_assert!(false, "the retired taps' ring is full");
      std::mem::forget(tap);
    }
  }

  /// Moves every playing voice towards its slot's parameters, once a block.
  fn follow_parameters(&mut self) {
    for (voice, parameters) in self.voices.iter_mut().zip(self.parameters.iter()) {
      if let Some(voice) = voice {
        voice.follow(parameters, self.ramp_frames);
      }
    }
  }

  /// Publishes the position of every playing voice, once a buffer, and returns their number.
  fn report(&self) -> u32 {
    let mut count: u32 = 0;

    for voice in self.voices.iter().flatten() {
      self.statuses[voice.id.slot as usize].write(voice.id.generation, Self::get_playback(voice));
      count += 1;
    }

    count
  }

  fn find_voice(&mut self, id: AudioVoiceId) -> Option<&mut Box<Voice>> {
    self
      .voices
      .get_mut(id.slot as usize)?
      .as_mut()
      .filter(|voice| voice.id.generation == id.generation)
  }

  /// Returns the voice in `slot` to the control side, which frees it and its slot.
  fn retire(slot: &mut Option<Box<Voice>>, retired: &mut Producer<Box<Voice>>, statuses: &[VoiceStatus]) {
    let Some(voice) = slot.take() else {
      return;
    };

    statuses[voice.id.slot as usize].write(
      voice.id.generation,
      AudioVoicePlayback {
        state: AudioVoiceState::Ended,
        frame: voice.get_frame(),
      },
    );

    // The ring holds one entry per slot, and a slot is reused only after its voice came back, so the ring is never
    // full. If it were, a debug build stops here, and a release build leaks the voice rather than freeing it on this
    // thread.
    if let Err(xrf_collections::rtrb::PushError::Full(voice)) = retired.push(voice) {
      debug_assert!(false, "the retired voices' ring is full");
      std::mem::forget(voice);
    }
  }

  fn get_playback(voice: &Voice) -> AudioVoicePlayback {
    AudioVoicePlayback {
      state: voice.get_state(),
      frame: voice.get_frame(),
    }
  }

  fn get_frames(seconds: f64, rate: u32) -> u32 {
    (seconds * f64::from(rate)).round() as u32
  }
}
