use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_audio_scene::{AudioGains, AudioSceneProducer};

use crate::acoustics::audio_acoustics::AudioAcoustics;
use crate::acoustics::audio_spatialization::AudioSpatialization;
use crate::acoustics::scene::simulation_pace::SimulationPace;
use crate::control::engine::audio_engine_parts::AudioEngineParts;
use crate::control::engine::audio_engine_settings::AudioEngineSettings;
use crate::control::server::audio_control::AudioControl;
use crate::control::server::control_request::ControlRequest;
use crate::control::server::control_runtime::ControlRuntime;
use crate::control::server::events::audio_event::AudioEvent;
use crate::mixer::audio_mixer::AudioMixer;
use crate::mixer::meter::audio_mixer_meter::AudioMixerMeter;
use crate::output::offline::offline_render::OfflineRender;
use crate::scene::host::audio_asset_source::AudioAssetSource;
use crate::scene::host::audio_scene_geometry::AudioSceneGeometry;
use crate::scene::render::bank::sound_bank::SoundBank;
use crate::scene::render::stream_launcher::StreamLauncher;
use crate::scene::report::audio_scene_report::AudioSceneReport;

/// Audio runtime without a device or a control thread, clocked by the frames it renders.
///
/// The control side ticks every 10 ms of frames however the renders are cut, and sounds are read and streams decoded
/// inline at each tick, so a render with scenes and streams repeats exactly.
pub struct OfflineSession {
  control: AudioControl,
  render: OfflineRender,
  /// Frames rendered between control ticks.
  tick_frames: usize,
  /// Frames left before the next tick.
  until_tick: usize,
  /// Frames rendered so far, the session's clock.
  rendered: u64,
  /// Instant of frame zero, from which ticks are timed.
  began: Instant,
}

impl OfflineSession {
  /// Interval between control ticks, the same as the control thread's.
  const TICK: Duration = Duration::from_millis(10);

  /// Creates a session with dry sound.
  pub fn new(settings: AudioEngineSettings, output_rate: u32) -> Self {
    Self::with_acoustics(settings, output_rate, AudioAcoustics::default())
  }

  /// Creates a session with spatial voices placed by `acoustics`. A scene's walls are built and its reverb simulated on
  /// a thread in real time, so both arrive some ticks later, however fast the session renders.
  pub fn with_acoustics(settings: AudioEngineSettings, output_rate: u32, acoustics: AudioAcoustics) -> Self {
    Self::open(settings, output_rate, acoustics, SimulationPace::RealTime)
  }

  /// Creates a session with spatial voices placed by `acoustics`, simulated inline at the live intervals on the
  /// session's clock, so the result depends only on the frames sent. A scene's walls are built when it opens.
  pub fn with_stepped_acoustics(settings: AudioEngineSettings, output_rate: u32, acoustics: AudioAcoustics) -> Self {
    Self::open(settings, output_rate, acoustics, SimulationPace::Stepped)
  }

  fn open(settings: AudioEngineSettings, output_rate: u32, acoustics: AudioAcoustics, pace: SimulationPace) -> Self {
    let AudioEngineParts { engine, mixer } = AudioEngineParts::with_acoustics(settings, acoustics);
    let render: OfflineRender = OfflineRender::new(mixer, output_rate);
    let control: AudioControl = AudioControl::new(
      engine,
      Box::new(|_: AudioEvent| {}),
      Duration::from_millis(50),
      ControlRuntime {
        bank: SoundBank::inline(),
        streams: StreamLauncher::Pumped(Vec::new()),
        tick: Self::TICK,
        pace,
      },
    );

    Self {
      control,
      tick_frames: ((Self::TICK.as_secs_f64() * f64::from(render.get_output_rate())) as usize).max(1),
      until_tick: 0,
      rendered: 0,
      began: Instant::now(),
      render,
    }
  }

  /// Opens a scene fed through the returned producer, with sounds from `assets` and walls from `geometry`.
  pub fn open_scene(
    &mut self,
    assets: Arc<dyn AudioAssetSource>,
    geometry: Option<Arc<dyn AudioSceneGeometry>>,
  ) -> AudioSceneProducer {
    let (producer, consumer) = AudioSceneProducer::open();

    // Only a shutdown breaks the control's flow.
    let _ = self.control.handle(ControlRequest::OpenScene {
      consumer,
      assets,
      geometry,
    });

    producer
  }

  /// Places sounds for headphones or speakers from the next tick.
  pub fn set_spatialization(&mut self, spatialization: AudioSpatialization) {
    let _ = self.control.handle(ControlRequest::SetSpatialization(spatialization));
  }

  /// Sets the master and bus gains.
  pub fn set_gains(&mut self, gains: AudioGains) {
    let _ = self.control.handle(ControlRequest::SetGains(gains));
  }

  pub fn get_output_rate(&self) -> u32 {
    self.render.get_output_rate()
  }

  /// Returns how many frames early a scene's frame must be sent for its sounds to start exactly on time: one tick and
  /// one mixer block.
  pub fn get_lead_frames(&self) -> u64 {
    (self.tick_frames + AudioMixer::BLOCK_FRAMES) as u64
  }

  /// Renders the next `frames` stereo frames, interleaved.
  pub fn render(&mut self, frames: usize) -> Vec<f32> {
    let mut out: Vec<f32> = vec![0.0; frames * 2];

    self.render_into(&mut out);
    out
  }

  /// Fills `out` with the next stereo frames, interleaved, ticking the control side on the session's clock.
  pub fn render_into(&mut self, out: &mut [f32]) {
    let mut written: usize = 0;
    let frames: usize = out.len() / 2;

    while written < frames {
      if self.until_tick == 0 {
        let now: Instant =
          self.began + Duration::from_secs_f64(self.rendered as f64 / f64::from(self.render.get_output_rate()));

        self.control.tick(now);
        self.control.get_streams().pump();
        self.until_tick = self.tick_frames;
      }

      let count: usize = self.until_tick.min(frames - written);

      self.render.render_into(&mut out[written * 2..(written + count) * 2]);
      self.until_tick -= count;
      self.rendered += count as u64;
      written += count;
    }
  }

  /// Returns the report of the host's scene `scene` as of the last tick, or `None` when it is not open.
  pub fn describe_scene(&self, scene: u32) -> Option<AudioSceneReport> {
    self.control.describe_scene(scene)
  }

  pub fn get_meter(&self) -> &AudioMixerMeter {
    self.render.get_meter()
  }
}
