use std::sync::Arc;
use std::sync::mpsc::Sender;

use xrf_math::Vector3d;
use xrf_math::glam::{Vec3, Vec4};
use xrf_renderer_contract::StaticObjectSkyVisibility;
use xrf_streaming::{LoadPriority, LoadWorkers, LoaderReceiver};
use xrf_visual::{EngineSpace, HemiEstimate, HemiEstimator};

use crate::host::world_level_read::WorldLevelRead;
use crate::host::world_level_source::WorldLevelSource;
use crate::level::loading::loader_once::LoaderOnce;
use crate::level::streaming::objects::lighting::estimate_request::EstimateRequest;
use crate::level::streaming::objects::lighting::object_estimate::ObjectEstimate;
use crate::level::streaming::objects::lighting::object_lighting::ObjectLighting;
use crate::level::streaming::objects::models::object_model::ObjectModel;
use crate::level::streaming::objects::models::object_models::ObjectModels;
use crate::level::streaming::objects::wanted_object::WantedObject;

/// Estimator of object lighting on the workers, for spawned and hosted objects (`CROS_impl`).
///
/// The level's estimator is read once, then each frame's requests run in one job. Requests wait for the estimator on
/// the render thread, so no worker blocks while the level's collision is built.
pub(crate) struct ObjectEstimates {
  workers: LoadWorkers,
  /// Pending estimator read, taken once.
  reading: LoaderOnce<Arc<HemiEstimator>>,
  /// Level estimator once read; `None` when it is unreadable or the source has no level, so `fallback` applies.
  estimator: Option<Arc<HemiEstimator>>,
  /// Lighting of objects when there is no level estimator ([`WorldLevelSource::get_fallback_hemisphere`]).
  fallback: Option<StaticObjectSkyVisibility>,
  /// Requests since the last job started.
  requests: Vec<EstimateRequest>,
  sender: Sender<Vec<ObjectEstimate>>,
  receiver: LoaderReceiver<Vec<ObjectEstimate>>,
  /// Requests made so far, which gives the next one its number.
  requested: u32,
}

impl ObjectEstimates {
  /// Distance in metres a movable object moves from its last estimate before it is estimated again.
  const RELIGHT_DISTANCE: f32 = 1.0;

  /// Starts reading the level estimator from `source` on the workers.
  pub(crate) fn start(source: &Arc<dyn WorldLevelSource>, workers: &LoadWorkers) -> Self {
    let reader: Arc<dyn WorldLevelSource> = Arc::clone(source);
    let (sender, receiver) = LoaderReceiver::channel();

    Self {
      workers: workers.clone(),
      reading: LoaderOnce::spawn(
        workers,
        "object lighting",
        &source.launch_inputs(workers, WorldLevelRead::Hemi),
        move || reader.read_hemi(),
      ),
      estimator: None,
      fallback: source.get_fallback_hemisphere(),
      requests: Vec::new(),
      sender,
      receiver,
      requested: 0,
    }
  }

  /// Requests the lighting of `object` at its current place with its model's `sphere`, and returns the request number
  /// that a later [`Self::take`] reports.
  pub(crate) fn request(&mut self, object: &mut WantedObject, sphere: Vec4) -> u32 {
    self.requested += 1;
    self.requests.push(EstimateRequest {
      number: self.requested,
      key: object.key,
      transform: object.place.transform,
      sphere,
    });
    object.estimated_at = object.place.transform.w_axis.truncate();

    self.requested
  }

  /// Drops the pending requests and results but keeps the estimator, since their keys may name other objects from now
  /// on.
  pub(crate) fn clear(&mut self) {
    let (sender, receiver) = LoaderReceiver::channel();

    self.requests.clear();
    self.sender = sender;
    self.receiver = receiver;
  }

  /// Requests new lighting for a settled object that moved `RELIGHT_DISTANCE` or more from its last estimate, one
  /// request at a time.
  ///
  /// The drawn lighting stays until the result arrives. A first-person object, or one whose model is not in the scene,
  /// is skipped.
  pub(crate) fn relight(&mut self, object: &mut WantedObject, models: &ObjectModels) {
    let distance: f32 = object.place.transform.w_axis.truncate().distance(object.estimated_at);

    if object.is_first_person() || object.lighting != ObjectLighting::Settled || distance < Self::RELIGHT_DISTANCE {
      return;
    }

    if let Some(ObjectModel::Posted { sphere, .. }) = models.find(&object.model) {
      object.lighting = ObjectLighting::Updating(self.request(object, *sphere));
    }
  }

  /// Returns the number of requests made so far.
  #[cfg(test)]
  pub(crate) fn count_requested(&self) -> u32 {
    self.requested
  }

  /// Takes the estimates finished since the last call, then starts one job for the new requests once the estimator is
  /// read.
  ///
  /// Results therefore arrive on a later frame. Without an estimator, every request gets the fallback at once.
  pub(crate) fn take(&mut self) -> Vec<ObjectEstimate> {
    if let Some(estimator) = self.reading.take() {
      self.estimator = Some(estimator);
    }

    let mut taken: Vec<ObjectEstimate> = self.receiver.try_iter().flatten().collect();

    if !self.requests.is_empty() && !self.reading.is_pending() {
      let requests: Vec<EstimateRequest> = std::mem::take(&mut self.requests);

      match self.estimator.clone() {
        Some(estimator) => {
          let sender: Sender<Vec<ObjectEstimate>> = self.sender.clone();

          self.workers.submit(LoadPriority::Normal, move || {
            xrf_profiler::scope!("estimate object lighting");

            let _ = sender.send(
              requests
                .iter()
                .map(|request| ObjectEstimate {
                  request: request.number,
                  key: request.key,
                  hemisphere: Some(Self::estimate(&estimator, request)),
                })
                .collect(),
            );
          });
        }
        None => taken.extend(requests.iter().map(|request| ObjectEstimate {
          request: request.number,
          key: request.key,
          hemisphere: self.fallback,
        })),
      }
    }

    taken
  }

  /// Estimates lighting at the sphere of `request` with its placed centre and radius; the result is in renderer space.
  fn estimate(estimator: &HemiEstimator, request: &EstimateRequest) -> StaticObjectSkyVisibility {
    let centre: Vec3 = EngineSpace::mirror(request.transform.transform_point3(request.sphere.truncate()));
    let scale: f32 = request
      .transform
      .x_axis
      .truncate()
      .length()
      .max(request.transform.y_axis.truncate().length())
      .max(request.transform.z_axis.truncate().length());

    let estimate: HemiEstimate = estimator.estimate(&Vector3d::from(centre), request.sphere.w * scale);

    StaticObjectSkyVisibility {
      cube: estimate.cube.to_renderer_space().faces,
      sky: estimate.sky,
    }
  }
}
