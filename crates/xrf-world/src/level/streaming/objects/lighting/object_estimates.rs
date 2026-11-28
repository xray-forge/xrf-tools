use std::sync::Arc;
use std::sync::mpsc::Sender;

use xrf_math::Vector3d;
use xrf_math::glam::Vec3;
use xrf_renderer::{EngineSpace, LoaderReceiver, RenderWorkers};
use xrf_visual::{HemiEstimate, HemiEstimator};

use crate::host::world_level_source::WorldLevelSource;
use crate::level::loading::loader_once::LoaderOnce;
use crate::level::streaming::objects::lighting::estimate_ask::EstimateAsk;
use crate::level::streaming::objects::lighting::object_estimate::ObjectEstimate;

/// Estimates how the level lights the objects asked, where each stands, on the workers: the level's estimator read
/// once (`CROS_impl`'s estimate, as a level's own spawn is lit by), then each frame's asks in one job.
pub(crate) struct ObjectEstimates {
  workers: RenderWorkers,
  /// The level's estimator on its way, its answer taken once.
  reading: LoaderOnce<Arc<HemiEstimator>>,
  /// The level's estimator once read; none where it cannot be, which leaves every object unlit by it.
  estimator: Option<Arc<HemiEstimator>>,
  /// Asked since the last job started.
  asked: Vec<EstimateAsk>,
  sender: Sender<Vec<ObjectEstimate>>,
  receiver: LoaderReceiver<Vec<ObjectEstimate>>,
  /// Jobs started whose answers are not taken yet.
  running: u32,
}

impl ObjectEstimates {
  /// Starts reading the level's estimator from `source` on the workers.
  pub(crate) fn start(source: &Arc<dyn WorldLevelSource>, workers: &RenderWorkers) -> Self {
    let reader: Arc<dyn WorldLevelSource> = Arc::clone(source);
    let (sender, receiver) = LoaderReceiver::channel();

    Self {
      workers: workers.clone(),
      reading: LoaderOnce::spawn(workers, "object lighting", move || reader.read_hemi()),
      estimator: None,
      asked: Vec::new(),
      sender,
      receiver,
      running: 0,
    }
  }

  /// Asks how the level lights one object where it stands, answered by a later [`Self::take`].
  pub(crate) fn ask(&mut self, ask: EstimateAsk) {
    self.asked.push(ask);
  }

  /// Whether nothing is asked or on its way.
  pub(crate) fn is_idle(&self) -> bool {
    self.asked.is_empty() && self.running == 0
  }

  /// The estimates finished since the last call; starts one job over what was asked since, once the level's
  /// estimator is read, and answers each at once with none where the level has none.
  pub(crate) fn take(&mut self) -> Vec<ObjectEstimate> {
    if let Some(estimator) = self.reading.take() {
      self.estimator = Some(estimator);
    }

    let mut taken: Vec<ObjectEstimate> = Vec::new();

    if !self.asked.is_empty() && !self.reading.is_pending() {
      let asked: Vec<EstimateAsk> = std::mem::take(&mut self.asked);

      match self.estimator.clone() {
        Some(estimator) => {
          let sender: Sender<Vec<ObjectEstimate>> = self.sender.clone();

          self.running += 1;
          self.workers.spawn(move || {
            let _ = sender.send(
              asked
                .iter()
                .map(|ask| ObjectEstimate {
                  key: ask.key,
                  transform: ask.transform,
                  estimate: Some(Self::estimate(&estimator, ask)),
                })
                .collect(),
            );
          });
        }
        None => taken.extend(asked.iter().map(|ask| ObjectEstimate {
          key: ask.key,
          transform: ask.transform,
          estimate: None,
        })),
      }
    }

    for answered in self.receiver.try_iter() {
      self.running = self.running.saturating_sub(1);
      taken.extend(answered);
    }

    taken
  }

  /// How the level lights an object whose model's sphere stands where `ask` places it, as a level's own spawned objects
  /// are estimated: at the sphere's centre in engine space, at its radius as placed.
  fn estimate(estimator: &HemiEstimator, ask: &EstimateAsk) -> HemiEstimate {
    let centre: Vec3 = EngineSpace::mirror(ask.transform.transform_point3(ask.sphere.truncate()));
    let scale: f32 = ask
      .transform
      .x_axis
      .truncate()
      .length()
      .max(ask.transform.y_axis.truncate().length())
      .max(ask.transform.z_axis.truncate().length());

    estimator.estimate(&Vector3d::from(centre), ask.sphere.w * scale)
  }
}
