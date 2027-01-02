use std::sync::Arc;
use std::time::Duration;

use xrf_math::Vector3d;
use xrf_math::glam::Vec3;
use xrf_streaming::{LoadPriority, LoadWorkers, LoaderReceiver};
use xrf_visual::{HemiEstimate, HemiEstimator};

use crate::host::world_level_read::WorldLevelRead;
use crate::host::world_scene_source::WorldSceneSource;
use crate::level::loading::loader_once::LoaderOnce;

/// Hemi below which the camera is indoors, `get_luminocity_hemi() < 0.05` (`CGamePersistent::WeathersUpdate`); it
/// matches five eighths of the sky's samples being open.
const INDOOR_HEMI: f32 = 0.05;

/// Time between estimates; the engine instead casts five sky rays per frame (`ps_r2_dhemi_count`).
const ESTIMATE_INTERVAL: Duration = Duration::from_millis(200);

/// Share of the way to the estimate that the smoothed hemi moves per second, `ps_r2_lt_smooth`.
const SMOOTHING: f32 = 1.0;

/// Openness to the sky at the camera, kept as `CROS_impl` keeps the actor's hemi.
///
/// It is estimated on the workers at intervals and smoothed towards each estimate (`update_smooth`). Only the sky
/// counts: the engine adds the level's lights, which would make a lamplit hall count as outdoors, with gusts and loud
/// rain under its roof.
///
/// The estimator ([`WorldSceneSource::read_hemi`]) is read apart from the particles, so a level with unreadable
/// particles still has it.
pub(crate) struct CameraHemi {
  /// Estimator still being read from the level; empty once taken.
  reading: LoaderOnce<Arc<HemiEstimator>>,
  estimator: Option<Arc<HemiEstimator>>,
  /// Requested estimate, not taken yet.
  pending: Option<LoaderReceiver<HemiEstimate>>,
  /// Last estimate, `hemi_value` and `hemi_cube`.
  value: Option<HemiEstimate>,
  /// Smoothed hemi, `hemi_smooth`; one half until the first estimate replaces it.
  smooth: f32,
  /// Smoothed cube, `hemi_cube_smooth`, with its faces in the order of `HemiCube`.
  cube_smooth: [f32; 6],
  /// Due time of the next estimate, and the time of the last smoothing, on the engine's clock.
  due: Duration,
  smoothed_at: Option<Duration>,
  workers: LoadWorkers,
}

impl CameraHemi {
  /// Starts reading the level's estimator from `source` on the workers; nothing is estimated before it arrives.
  pub(crate) fn read(source: &Arc<dyn WorldSceneSource>, workers: &LoadWorkers) -> Self {
    let reader: Arc<dyn WorldSceneSource> = Arc::clone(source);

    Self {
      reading: LoaderOnce::spawn(
        workers,
        "camera hemi estimator",
        &source.launch_inputs(workers, WorldLevelRead::Hemi),
        move || reader.read_hemi(),
      ),
      estimator: None,
      pending: None,
      value: None,
      smooth: 0.5,
      cube_smooth: [0.5; 6],
      due: Duration::ZERO,
      smoothed_at: None,
      workers: workers.clone(),
    }
  }

  /// Takes a finished estimate, requests the next one when due, and smooths the hemi to `now` on the engine's clock.
  ///
  /// `eye` is the camera position in engine space.
  pub(crate) fn advance(&mut self, eye: Vec3, now: Duration) {
    if let Some(estimator) = self.reading.take() {
      self.estimator = Some(estimator);
    }

    // A worker that never replied leaves nothing pending, so the next estimate is requested.
    if let Some(value) = LoaderReceiver::take_answer(&mut self.pending, "camera hemi") {
      // The first estimate is applied without smoothing, as the engine's first update does.
      if self.value.is_none() {
        self.smooth = value.sky;
        self.cube_smooth = value.cube.faces;
      }

      self.value = Some(value);
    }

    if self.pending.is_none()
      && now >= self.due
      && let Some(estimator) = &self.estimator
    {
      let (sender, receiver) = LoaderReceiver::channel();
      let estimator: Arc<HemiEstimator> = Arc::clone(estimator);

      self.workers.submit(LoadPriority::Background, move || {
        xrf_profiler::scope!("estimate camera hemi");

        let _ = sender.send(estimator.estimate_sky(&Vector3d::from(eye)));
      });
      self.pending = Some(receiver);
      self.due = now + ESTIMATE_INTERVAL;
    }

    if let (Some(value), Some(at)) = (self.value, self.smoothed_at) {
      let share: f32 = (now.saturating_sub(at).as_secs_f32() * SMOOTHING).clamp(0.0, 1.0);

      self.smooth += (value.sky - self.smooth) * share;

      for (smooth, face) in self.cube_smooth.iter_mut().zip(value.cube.faces) {
        *smooth += (face - *smooth) * share;
      }
    }

    self.smoothed_at = Some(now);
  }

  /// Returns the smoothed hemi, or `None` when the level has no estimator.
  pub(crate) fn get_smooth(&self) -> Option<f32> {
    self.estimator.is_some().then_some(self.smooth)
  }

  /// Returns the brightest face of the smoothed cube except the one facing down, which sets the volume of the rain loop
  /// (`CEffect_Rain::OnFrame`); `None` when the level has no estimator.
  pub(crate) fn get_open_sky(&self) -> Option<f32> {
    let [px, py, pz, nx, _, nz] = self.cube_smooth;

    self.estimator.is_some().then(|| px.max(py).max(pz).max(nx).max(nz))
  }

  /// Returns whether the camera is indoors, never for a level without an estimator.
  ///
  /// Until the estimator and its first estimate arrive the camera counts as indoors, so no effect starts too early.
  pub(crate) fn is_indoors(&self) -> bool {
    self.reading.is_pending() || (self.estimator.is_some() && (self.value.is_none() || self.smooth < INDOOR_HEMI))
  }
}
