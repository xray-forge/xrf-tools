use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use xrf_audio_scene::AudioListener;

use crate::acoustics::audio_acoustics::AudioAcoustics;
use crate::acoustics::scene::scene_acoustics_state::SceneAcousticsState;
use crate::acoustics::scene::scene_geometry_state::SceneGeometryState;
use crate::acoustics::scene::simulated_source::SimulatedSource;
use crate::acoustics::scene::simulation_pace::SimulationPace;
use crate::acoustics::steam::simulation::direct_simulation::DirectSimulation;
use crate::acoustics::steam::simulation::reverb_simulation::ReverbSimulation;
use crate::acoustics::steam::simulation::simulated_scene::SimulatedScene;
use crate::scene::host::audio_scene_geometry::AudioSceneGeometry;

/// Steam Audio simulation of one scene, built from its geometry.
///
/// The sounds' ways through the walls are simulated by the caller, so a new sound starts with its own. The listener's
/// reverb costs many times more, and in real time has a thread.
pub(crate) struct SceneSimulation {
  /// `None` until the scene is built, and when it could not be.
  direct: Option<DirectSimulation>,
  /// Scene time at which the sounds were last simulated.
  directed_at: Option<Duration>,
  reverb: ReverbRun,
}

enum ReverbRun {
  RealTime(Arc<ReverbShared>),
  Stepped(Box<SteppedReverb>),
}

/// State shared with the thread that builds the scene and simulates its reverb.
struct ReverbShared {
  state: Mutex<SharedState>,
  wake: Condvar,
}

#[derive(Default)]
struct SharedState {
  /// Latest listener, until the thread takes it.
  listener: Option<AudioListener>,
  output: ReverbOutput,
  is_closed: bool,
}

/// Results that became ready since they were last taken.
#[derive(Default)]
struct ReverbOutput {
  walls: Option<BuiltWalls>,
  reverb: Option<SimulatedReverb>,
}

/// State of a scene's geometry and the simulation of its walls, `None` when it could not be built.
struct BuiltWalls {
  direct: Option<DirectSimulation>,
  geometry: SceneGeometryState,
}

struct SimulatedReverb {
  /// Reverb decay time around the listener in each band, in seconds.
  times: [f32; 3],
  run_time: Duration,
}

/// Reverb simulated inline, with the scene time of its last run. The simulation is `None` when the scene could not be
/// built.
struct SteppedReverb {
  simulation: Option<ReverbSimulation>,
  reflected_at: Option<Duration>,
  walls: Option<BuiltWalls>,
}

/// Options for building a scene: the threads that trace the reverb's rays and, in real time, the shared state that says
/// whether the scene closed meanwhile.
struct SceneBuild<'a> {
  reverb_threads: u32,
  shared: Option<&'a ReverbShared>,
}

/// Scene as built: its walls, and its reverb unless it could not be built.
struct BuiltScene {
  walls: BuiltWalls,
  reverb: Option<ReverbSimulation>,
}

impl SceneSimulation {
  /// Interval between simulations of the sounds' occlusion.
  const DIRECT_INTERVAL: Duration = Duration::from_millis(33);

  /// Interval between simulations of the listener's reverb.
  const REFLECTIONS_INTERVAL: Duration = Duration::from_millis(250);

  /// Threads that trace the reverb's rays in real time.
  const REVERB_THREADS: u32 = 2;

  /// Threads that trace the reverb's rays when stepped. Steam Audio seeds each thread's ray scattering from the wall
  /// clock's second: one thread repeats its rays within that second, while two share them out differently every run.
  const STEPPED_REVERB_THREADS: u32 = 1;

  /// Starts a simulation of the scene of `geometry` at `pace`.
  pub(crate) fn start(acoustics: AudioAcoustics, geometry: Arc<dyn AudioSceneGeometry>, pace: SimulationPace) -> Self {
    let reverb: ReverbRun = match pace {
      SimulationPace::RealTime => ReverbRun::RealTime(Self::spawn(acoustics, geometry)),
      SimulationPace::Stepped => ReverbRun::Stepped(Box::new(SteppedReverb::build(&acoustics, geometry.as_ref()))),
    };

    Self {
      direct: None,
      directed_at: None,
      reverb,
    }
  }

  /// Brings `state` to `now` on the scene's clock: the ways of `sources` to the `listener`, and the latest reverb.
  ///
  /// The sources are simulated once their interval has passed, or at once when `state` lacks one of them.
  pub(crate) fn update(
    &mut self,
    listener: &AudioListener,
    sources: &[SimulatedSource],
    now: Duration,
    state: &mut SceneAcousticsState,
  ) {
    let ReverbOutput { walls, reverb } = match &mut self.reverb {
      ReverbRun::RealTime(shared) => shared.exchange(listener),
      ReverbRun::Stepped(stepped) => stepped.step(listener, now),
    };

    if let Some(BuiltWalls { direct, geometry }) = walls {
      self.direct = direct;
      state.geometry = geometry;
    }

    if let Some(SimulatedReverb { times, run_time }) = reverb {
      state.reverb_times = times;
      state.reflections_time = run_time;
    }

    if let Some(direct) = &mut self.direct
      && (Self::is_due(self.directed_at, now, Self::DIRECT_INTERVAL)
        || sources.iter().any(|source| !state.sources.contains_key(&source.id)))
    {
      let run_started: Instant = Instant::now();

      state.sources = direct.run(listener, sources);

      // One that the simulator refused plays unobstructed, and is not asked for again before the next interval.
      for source in sources {
        state.sources.entry(source.id).or_default();
      }

      state.direct_time = run_started.elapsed();
      self.directed_at = Some(now);
    }
  }

  /// Returns whether `interval` has passed since `at`, or the scene's clock went back.
  fn is_due(at: Option<Duration>, now: Duration, interval: Duration) -> bool {
    at.is_none_or(|at| now < at || now - at >= interval)
  }

  fn spawn(acoustics: AudioAcoustics, geometry: Arc<dyn AudioSceneGeometry>) -> Arc<ReverbShared> {
    let shared: Arc<ReverbShared> = Arc::new(ReverbShared {
      state: Mutex::default(),
      wake: Condvar::new(),
    });
    let running: Arc<ReverbShared> = Arc::clone(&shared);

    if let Err(error) = thread::Builder::new()
      .name(String::from("xrf-audio-acoustics"))
      .spawn(move || Self::run(&acoustics, geometry.as_ref(), &running))
    {
      shared.lock().output.walls = Some(BuiltWalls {
        direct: None,
        geometry: SceneGeometryState::Failed(format!("The acoustics' simulation cannot start: {error}")),
      });
    }

    shared
  }

  /// Builds the scene, hands its walls over and simulates the reverb until the scene closes.
  fn run(acoustics: &AudioAcoustics, geometry: &dyn AudioSceneGeometry, shared: &ReverbShared) {
    let build: SceneBuild<'_> = SceneBuild {
      reverb_threads: Self::REVERB_THREADS,
      shared: Some(shared),
    };
    let Some(BuiltScene { walls, reverb }) = Self::build(acoustics, geometry, &build) else {
      return;
    };

    shared.lock().output.walls = Some(walls);

    let Some(reverb) = reverb else {
      return;
    };

    while let Some(listener) = shared.wait() {
      let simulated: SimulatedReverb = SimulatedReverb::run(&reverb, &listener);
      let rest: Option<Duration> = Self::REFLECTIONS_INTERVAL.checked_sub(simulated.run_time);

      shared.lock().output.reverb = Some(simulated);

      if let Some(rest) = rest {
        thread::sleep(rest);
      }
    }
  }

  /// Builds the simulations of the scene's geometry.
  ///
  /// Returns `None` when the acoustics do not run or the scene closed meanwhile, so a level left behind stops building
  /// beside the next one.
  fn build(
    acoustics: &AudioAcoustics,
    geometry: &dyn AudioSceneGeometry,
    build: &SceneBuild<'_>,
  ) -> Option<BuiltScene> {
    let is_closed = || build.shared.is_some_and(ReverbShared::is_closed);
    let steam = acoustics.get_steam()?;
    let started: Instant = Instant::now();

    if is_closed() {
      return None;
    }

    let mesh = geometry
      .read_mesh()
      .map_err(|error| format!("The scene's geometry cannot be read: {error}"));

    if is_closed() {
      return None;
    }

    let built: Result<SimulatedScene, String> =
      mesh.and_then(|mesh| SimulatedScene::build(steam, mesh, build.reverb_threads));

    Some(match built {
      Ok(SimulatedScene {
        direct,
        reverb,
        triangles,
      }) => {
        let build_time: Duration = started.elapsed();

        log::info!("The acoustics' scene holds {triangles} triangles, built in {build_time:?}");

        BuiltScene {
          walls: BuiltWalls {
            direct: Some(direct),
            geometry: SceneGeometryState::Ready { triangles, build_time },
          },
          reverb: Some(reverb),
        }
      }
      Err(reason) => {
        log::warn!("The scene's walls shape no sound: {reason}");

        BuiltScene {
          walls: BuiltWalls {
            direct: None,
            geometry: SceneGeometryState::Failed(reason),
          },
          reverb: None,
        }
      }
    })
  }
}

impl Drop for SceneSimulation {
  fn drop(&mut self) {
    if let ReverbRun::RealTime(shared) = &self.reverb {
      shared.lock().is_closed = true;
      shared.wake.notify_one();
    }
  }
}

impl ReverbShared {
  fn lock(&self) -> MutexGuard<'_, SharedState> {
    self.state.lock().unwrap_or_else(PoisonError::into_inner)
  }

  /// Gives the thread the latest `listener`, in place of one it has not taken yet, and takes what became ready.
  fn exchange(&self, listener: &AudioListener) -> ReverbOutput {
    let mut state = self.lock();

    state.listener = Some(*listener);
    self.wake.notify_one();

    std::mem::take(&mut state.output)
  }

  /// Waits for the next listener, or returns `None` once the scene closes.
  fn wait(&self) -> Option<AudioListener> {
    let mut state = self.lock();

    loop {
      if state.is_closed {
        return None;
      }

      if let Some(listener) = state.listener.take() {
        return Some(listener);
      }

      state = self.wake.wait(state).unwrap_or_else(PoisonError::into_inner);
    }
  }

  fn is_closed(&self) -> bool {
    self.lock().is_closed
  }
}

impl SimulatedReverb {
  /// Simulates the reverb around `listener`, none where that fails.
  fn run(simulation: &ReverbSimulation, listener: &AudioListener) -> Self {
    let started: Instant = Instant::now();

    Self {
      times: simulation.run(listener).unwrap_or([0.0; 3]),
      run_time: started.elapsed(),
    }
  }
}

impl SteppedReverb {
  /// Builds the scene inline.
  fn build(acoustics: &AudioAcoustics, geometry: &dyn AudioSceneGeometry) -> Self {
    let build: SceneBuild<'_> = SceneBuild {
      reverb_threads: SceneSimulation::STEPPED_REVERB_THREADS,
      shared: None,
    };
    let (walls, simulation): (Option<BuiltWalls>, Option<ReverbSimulation>) =
      match SceneSimulation::build(acoustics, geometry, &build) {
        Some(BuiltScene { walls, reverb }) => (Some(walls), reverb),
        None => (None, None),
      };

    Self {
      simulation,
      reflected_at: None,
      walls,
    }
  }

  /// Simulates the reverb around `listener` when due at `now`, and returns what became ready.
  fn step(&mut self, listener: &AudioListener, now: Duration) -> ReverbOutput {
    let reverb: Option<SimulatedReverb> = self
      .simulation
      .as_ref()
      .filter(|_| SceneSimulation::is_due(self.reflected_at, now, SceneSimulation::REFLECTIONS_INTERVAL))
      .map(|simulation| SimulatedReverb::run(simulation, listener));

    if reverb.is_some() {
      self.reflected_at = Some(now);
    }

    ReverbOutput {
      walls: self.walls.take(),
      reverb,
    }
  }
}
