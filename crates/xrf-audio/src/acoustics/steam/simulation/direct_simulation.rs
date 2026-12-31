use std::sync::Arc;

use audionimbus::{
  CustomRayTracer, Direct, DirectSimulationParameters, DirectSimulationSettings, Occlusion, OcclusionAlgorithm,
  SimulationInputs, SimulationParameters, SimulationSettings, SimulationSharedInputs, Simulator, Source, Transmission,
  TransmissionParameters,
};
use xrf_audio_scene::AudioListener;
use xrf_collections::HashMap;

use crate::acoustics::scene::simulated_source::SimulatedSource;
use crate::acoustics::scene::source_acoustics::SourceAcoustics;
use crate::acoustics::steam::simulation::traced_scene::TracedScene;
use crate::acoustics::steam::steam_audio::SteamAudio;
use crate::acoustics::steam::steam_space::SteamSpace;
use crate::mixer::audio_mixer::AudioMixer;

/// Steam Audio's simulation of each sound's way through a scene's walls.
///
/// The scene is the last field, so the simulator and the sources holding it drop first.
pub(crate) struct DirectSimulation {
  simulator: Simulator<CustomRayTracer, Direct>,
  sources: HashMap<u64, Source<Direct>>,
  _scene: Arc<TracedScene>,
}

impl DirectSimulation {
  /// Points sampled around each sound; more of them make it slide into occlusion rather than step.
  const OCCLUSION_SAMPLES: u32 = 16;

  /// Radius of a sound for its occlusion, in metres.
  const OCCLUSION_RADIUS: f32 = 1.0;

  /// Height above its position a sound's occlusion is traced from, in metres.
  ///
  /// A level places zones and objects by their foot, often slightly sunk into the ground, which would occlude them for
  /// every listener. Half a metre clears the ground without passing through a ceiling.
  const OCCLUSION_LIFT: f32 = 0.5;

  /// Number of walls whose transmission counts, nearest the listener first.
  const TRANSMISSION_RAYS: u32 = 4;

  /// Creates the simulation of the walls of `scene`, without sounds.
  pub(crate) fn try_new(steam: &SteamAudio, scene: Arc<TracedScene>) -> Result<Self, String> {
    let settings = SteamAudio::get_audio_settings(AudioMixer::DEFAULT_OUTPUT_RATE);
    let mut simulator: Simulator<CustomRayTracer, Direct> = Simulator::try_new(
      steam.get_context(),
      &SimulationSettings::new(&settings)
        .with_direct(DirectSimulationSettings {
          max_num_occlusion_samples: Self::OCCLUSION_SAMPLES,
        })
        .with_custom_ray_tracer(TracedScene::RAY_BATCH),
    )
    .map_err(|error| format!("Steam Audio's direct simulator is not made: {error}"))?;

    scene.attach(&mut simulator);
    simulator.commit();

    Ok(Self {
      simulator,
      sources: HashMap::new(),
      _scene: scene,
    })
  }

  /// Returns the occlusion of each source for `listener`, leaving out a source the simulator refuses, which then plays
  /// unobstructed.
  pub(crate) fn run(&mut self, listener: &AudioListener, sources: &[SimulatedSource]) -> HashMap<u64, SourceAcoustics> {
    let mut is_changed: bool = false;

    self.sources.retain(|id, source| {
      let is_kept: bool = sources.iter().any(|it| it.id == *id);

      if !is_kept {
        self.simulator.remove_source(source);
        is_changed = true;
      }

      is_kept
    });

    for simulated in sources {
      if self.sources.contains_key(&simulated.id) {
        continue;
      }

      match Source::try_new(&self.simulator) {
        Ok(source) => {
          self.simulator.add_source(&source);
          self.sources.insert(simulated.id, source);
          is_changed = true;
        }
        Err(error) => log::warn!("A sound's way through the walls is not simulated: {error}"),
      }
    }

    if is_changed {
      self.simulator.commit();
    }

    let parameters = SimulationParameters::new().with_direct(
      DirectSimulationParameters::new().with_occlusion(
        Occlusion::new(OcclusionAlgorithm::Volumetric {
          radius: Self::OCCLUSION_RADIUS,
          num_occlusion_samples: Self::OCCLUSION_SAMPLES,
        })
        .with_transmission(TransmissionParameters {
          num_transmission_rays: Self::TRANSMISSION_RAYS,
        }),
      ),
    );

    for simulated in sources {
      if let Some(source) = self.sources.get(&simulated.id) {
        let [x, y, z] = simulated.position;
        let inputs = SimulationInputs {
          source: SteamSpace::convert_source([x, y + Self::OCCLUSION_LIFT, z]),
          parameters: parameters.clone(),
        };

        if let Err(error) = source.set_direct_inputs(&inputs) {
          log::warn!("A sound's way through the walls is not simulated: {error:?}");
        }
      }
    }

    if let Err(error) = self
      .simulator
      .set_shared_direct_inputs(&SimulationSharedInputs::new(SteamSpace::convert_listener(listener)).with_direct())
    {
      log::warn!("The sounds' ways through the walls are not simulated: {error:?}");

      return HashMap::new();
    }

    self.simulator.run_direct();

    self
      .sources
      .iter()
      .filter_map(|(id, source)| {
        let outputs = source.get_direct_outputs().ok()?;
        let transmission: [f32; 3] = match outputs.transmission {
          Some(Transmission::FrequencyDependent(bands) | Transmission::FrequencyIndependent(bands)) => bands.0,
          None => [1.0; 3],
        };

        Some((
          *id,
          SourceAcoustics {
            occlusion: outputs.occlusion.unwrap_or(1.0),
            transmission,
          },
        ))
      })
      .collect()
  }
}
