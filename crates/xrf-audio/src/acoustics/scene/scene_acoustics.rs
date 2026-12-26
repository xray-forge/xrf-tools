use std::sync::Arc;
use std::time::Duration;

use xrf_audio_scene::AudioListener;

use crate::acoustics::audio_acoustics::AudioAcoustics;
use crate::acoustics::scene::scene_acoustics_state::SceneAcousticsState;
use crate::acoustics::scene::scene_geometry_state::SceneGeometryState;
use crate::acoustics::scene::simulated_source::SimulatedSource;
use crate::acoustics::scene::simulation_pace::SimulationPace;
use crate::acoustics::scene::source_acoustics::SourceAcoustics;
#[cfg(feature = "steam-audio")]
use crate::acoustics::steam::simulation::scene_simulation::SceneSimulation;
use crate::scene::host::audio_scene_geometry::AudioSceneGeometry;
use crate::scene::report::audio_acoustics_report::AudioAcousticsReport;
use crate::voice::voice_spatial::VoiceSpatial;

/// Acoustics of a scene on the control thread, with a simulation when they run and the host gave the scene's geometry.
///
/// Each tick hands the simulation the spatial sounds and reads its latest result; in real time it never waits for one.
pub(crate) struct SceneAcoustics {
  #[cfg(feature = "steam-audio")]
  acoustics: AudioAcoustics,
  /// Reason the scene plays dry, or `None` while the acoustics run.
  failure: Option<String>,
  #[cfg(feature = "steam-audio")]
  simulation: Option<SceneSimulation>,
  latest: SceneAcousticsState,
}

impl SceneAcoustics {
  /// Opens the acoustics of a scene with the walls of `geometry`, simulated at `pace`.
  pub(crate) fn open(
    acoustics: &AudioAcoustics,
    geometry: Option<Arc<dyn AudioSceneGeometry>>,
    pace: SimulationPace,
  ) -> Self {
    let failure: Option<String> = acoustics.get_failure().map(str::to_owned);

    #[cfg(feature = "steam-audio")]
    {
      let mut simulation: Option<SceneSimulation> = geometry
        .filter(|_| failure.is_none())
        .map(|geometry| SceneSimulation::start(acoustics.clone(), geometry, pace));
      let geometry: SceneGeometryState = if simulation.is_some() {
        SceneGeometryState::Building
      } else {
        SceneGeometryState::Absent
      };
      let latest: SceneAcousticsState = simulation
        .as_mut()
        .and_then(SceneSimulation::take)
        .unwrap_or_else(|| SceneAcousticsState::new(geometry));

      Self {
        acoustics: acoustics.clone(),
        failure,
        simulation,
        latest,
      }
    }

    #[cfg(not(feature = "steam-audio"))]
    {
      let _ = (geometry, pace);

      Self {
        failure,
        latest: SceneAcousticsState::new(SceneGeometryState::Absent),
      }
    }
  }

  /// Returns whether spatial sounds are heard through the acoustics.
  pub(crate) fn is_running(&self) -> bool {
    self.failure.is_none()
  }

  /// Creates the effects of a spatial voice at the mixer's `rate`, or `None` when they cannot be made and it plays dry.
  pub(crate) fn create_voice_spatial(&self, rate: u32) -> Option<Box<VoiceSpatial>> {
    #[cfg(feature = "steam-audio")]
    {
      VoiceSpatial::for_acoustics(&self.acoustics, rate)
    }

    #[cfg(not(feature = "steam-audio"))]
    {
      let _ = rate;

      None
    }
  }

  /// Returns the share of each band the air lets through between `listener` and a sound at `position`.
  pub(crate) fn get_air_absorption(&self, listener: &AudioListener, position: [f32; 3]) -> [f32; 3] {
    #[cfg(feature = "steam-audio")]
    if let Some(steam) = self.acoustics.get_steam() {
      return steam.get_air_absorption(position, listener.position);
    }

    let _ = (listener, position);

    [1.0; 3]
  }

  /// Gives the simulation the listener and `sources` at `now` on the scene's clock, and takes its latest result.
  pub(crate) fn simulate(&mut self, listener: &AudioListener, sources: &[SimulatedSource], now: Duration) {
    #[cfg(feature = "steam-audio")]
    if let Some(simulation) = &mut self.simulation {
      simulation.submit(listener, sources, now);

      if let Some(state) = simulation.take() {
        self.latest = state;
      }
    }

    #[cfg(not(feature = "steam-audio"))]
    let _ = (listener, sources, now);
  }

  /// Returns the occlusion of source `id`, unobstructed until the simulation covers it.
  pub(crate) fn get_source(&self, id: u64) -> SourceAcoustics {
    self.latest.sources.get(&id).copied().unwrap_or_default()
  }

  pub(crate) fn get_reverb_times(&self) -> [f32; 3] {
    self.latest.reverb_times
  }

  pub(crate) fn report(&self) -> AudioAcousticsReport {
    let mut report: AudioAcousticsReport = AudioAcousticsReport {
      failure: self.failure.clone(),
      reverb_times: self.latest.reverb_times,
      direct_ms: Self::get_milliseconds(self.latest.direct_time),
      reflections_ms: Self::get_milliseconds(self.latest.reflections_time),
      ..AudioAcousticsReport::default()
    };
    let is_running: bool = self.failure.is_none();

    match &self.latest.geometry {
      SceneGeometryState::Absent if is_running => {
        report.geometry_failure = Some(String::from("The scene has no geometry"));
      }
      SceneGeometryState::Absent | SceneGeometryState::Building => {}
      SceneGeometryState::Ready { triangles, build_time } => {
        report.triangles = Some(*triangles);
        report.build_ms = Self::get_milliseconds(*build_time);
      }
      SceneGeometryState::Failed(reason) => report.geometry_failure = Some(reason.clone()),
    }

    report
  }

  fn get_milliseconds(time: Duration) -> f32 {
    time.as_secs_f32() * 1000.0
  }
}
