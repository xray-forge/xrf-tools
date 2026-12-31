#![expect(
  unsafe_code,
  reason = "reads Steam Audio's simulation outputs through the raw pointer it answers"
)]

use std::sync::Arc;

use audionimbus::{
  CoordinateSystem, CustomRayTracer, Parametric, ParametricParameters, ParametricSettings, Reflections,
  ReflectionsSharedInputs, SimulationInputs, SimulationParameters, SimulationSettings, SimulationSharedInputs,
  Simulator, Source,
};
use xrf_audio_scene::AudioListener;

use crate::acoustics::steam::mixer_reverb::MixerReverb;
use crate::acoustics::steam::simulation::traced_scene::TracedScene;
use crate::acoustics::steam::steam_audio::SteamAudio;
use crate::acoustics::steam::steam_space::SteamSpace;
use crate::mixer::audio_mixer::AudioMixer;

/// Steam Audio's simulation of the listener's reverb in a scene.
///
/// The scene is the last field, so the simulator and the source holding it drop first.
pub(crate) struct ReverbSimulation {
  simulator: Simulator<CustomRayTracer, (), Reflections, (), Parametric>,
  source: Source<(), Reflections, (), Parametric>,
  _scene: Arc<TracedScene>,
}

impl ReverbSimulation {
  /// Rays sent from the listener to find its reverb.
  const REVERB_RAYS: u32 = 4096;
  const REVERB_BOUNCES: u32 = 16;

  /// Directions sampled for each diffuse reflection of the reverb's rays.
  const REVERB_DIFFUSE_SAMPLES: u32 = 32;

  /// Creates the simulation of the walls of `scene`, whose rays are traced on `threads` threads.
  pub(crate) fn try_new(steam: &SteamAudio, scene: Arc<TracedScene>, threads: u32) -> Result<Self, String> {
    let settings = SteamAudio::get_audio_settings(AudioMixer::DEFAULT_OUTPUT_RATE);
    let mut simulator: Simulator<CustomRayTracer, (), Reflections, (), Parametric> = Simulator::try_new(
      steam.get_context(),
      &SimulationSettings::new(&settings)
        .with_reflections(ParametricSettings {
          max_num_rays: Self::REVERB_RAYS,
          num_diffuse_samples: Self::REVERB_DIFFUSE_SAMPLES,
          max_duration: MixerReverb::MAX_DURATION,
          max_num_sources: 1,
          num_threads: threads,
          max_order: 0,
        })
        .with_custom_ray_tracer(TracedScene::RAY_BATCH),
    )
    .map_err(|error| format!("Steam Audio's reverb simulator is not made: {error}"))?;

    scene.attach(&mut simulator);

    let source: Source<(), Reflections, (), Parametric> =
      Source::try_new(&simulator).map_err(|error| format!("Steam Audio's reverb source is not made: {error}"))?;

    simulator.add_source(&source);
    simulator.commit();

    Ok(Self {
      simulator,
      source,
      _scene: scene,
    })
  }

  /// Returns the reverb time around `listener` in each band, or `None` when the simulation fails or a time is not
  /// finite.
  pub(crate) fn run(&self, listener: &AudioListener) -> Option<[f32; 3]> {
    let at: CoordinateSystem = SteamSpace::convert_listener(listener);
    let inputs = SimulationInputs {
      source: at,
      parameters: SimulationParameters::new().with_reflections(ParametricParameters::default()),
    };
    let shared = SimulationSharedInputs::new(at).with_reflections(ReflectionsSharedInputs {
      num_rays: Self::REVERB_RAYS,
      num_bounces: Self::REVERB_BOUNCES,
      duration: MixerReverb::MAX_DURATION,
      order: 0,
      irradiance_min_distance: 1.0,
    });

    self.source.set_reflections_inputs(&inputs).ok()?;
    self.simulator.set_shared_reflections_inputs(&shared).ok()?;
    self.simulator.run_reflections().ok()?;

    let outputs = self.source.get_outputs_subset::<(), Reflections, ()>().ok()?;
    // SAFETY: the outputs hold the source's results until they are dropped, after this read.
    let times: [f32; 3] = unsafe { (*outputs.raw_ptr()).reflections.reverbTimes };

    times.iter().all(|time| time.is_finite()).then_some(times)
  }
}
