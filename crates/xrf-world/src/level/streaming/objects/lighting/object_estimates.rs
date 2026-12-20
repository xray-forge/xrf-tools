use std::sync::Arc;
use std::sync::mpsc::Sender;

use xrf_collections::HashMap;
use xrf_math::Vector3d;
use xrf_math::glam::{Vec3, Vec4};
use xrf_renderer_contract::{EngineSpace, LoadPriority, LoaderReceiver, RenderWorkers};
use xrf_visual::{HemiEstimate, HemiEstimator};

use crate::host::world_level_source::WorldLevelSource;
use crate::level::loading::loader_once::LoaderOnce;
use crate::level::streaming::objects::lighting::estimate_request::EstimateRequest;
use crate::level::streaming::objects::lighting::object_estimate::ObjectEstimate;
use crate::level::streaming::objects::lighting::object_lighting::ObjectLighting;
use crate::level::streaming::objects::models::model_name::ModelName;
use crate::level::streaming::objects::models::object_model::ObjectModel;
use crate::level::streaming::objects::wanted_object::WantedObject;

/// Estimates object lighting on the workers: reads the level's estimator once (`CROS_impl`, as for spawn objects), then
/// runs each frame's requests in one job.
pub(crate) struct ObjectEstimates {
  workers: RenderWorkers,
  /// Pending estimator read, taken once.
  reading: LoaderOnce<Arc<HemiEstimator>>,
  /// Level estimator once read; `None` when unreadable, leaving objects unlit by it.
  estimator: Option<Arc<HemiEstimator>>,
  /// Requests since the last job started.
  requests: Vec<EstimateRequest>,
  sender: Sender<Vec<ObjectEstimate>>,
  receiver: LoaderReceiver<Vec<ObjectEstimate>>,
  /// Requests made so far.
  #[cfg(test)]
  requested: usize,
}

impl ObjectEstimates {
  /// How far a movable object moves from where its lighting was estimated before it is estimated again, in metres.
  const RELIGHT_DISTANCE: f32 = 1.0;

  /// Starts reading the level estimator from `source` on the workers.
  pub(crate) fn start(source: &Arc<dyn WorldLevelSource>, workers: &RenderWorkers) -> Self {
    let reader: Arc<dyn WorldLevelSource> = Arc::clone(source);
    let (sender, receiver) = LoaderReceiver::channel();

    Self {
      workers: workers.clone(),
      reading: LoaderOnce::spawn(workers, "object lighting", move || reader.read_hemi()),
      estimator: None,
      requests: Vec::new(),
      sender,
      receiver,
      #[cfg(test)]
      requested: 0,
    }
  }

  /// Requests the lighting of `object` where it stands now, with its model's `sphere`, answered by a later
  /// [`Self::take`].
  pub(crate) fn request(&mut self, object: &mut WantedObject, sphere: Vec4) {
    #[cfg(test)]
    {
      self.requested += 1;
    }

    self.requests.push(EstimateRequest {
      key: object.key,
      transform: object.place.transform,
      sphere,
    });
    object.estimated_at = object.place.transform.w_axis.truncate();
  }

  /// Requests a settled object's lighting again once it stands `RELIGHT_DISTANCE` or more from where it was last
  /// estimated, one request at a time; its drawn lighting stays until the answer. A first-person object takes none,
  /// nor one whose model is not in the scene.
  pub(crate) fn relight(&mut self, object: &mut WantedObject, models: &HashMap<ModelName, ObjectModel>) {
    let distance: f32 = object.place.transform.w_axis.truncate().distance(object.estimated_at);

    if object.is_first_person() || object.lighting != ObjectLighting::Settled || distance < Self::RELIGHT_DISTANCE {
      return;
    }

    if let Some(ObjectModel::Posted { sphere, .. }) = models.get(&object.model) {
      self.request(object, *sphere);
      object.lighting = ObjectLighting::Updating;
    }
  }

  /// Returns the number of requests made so far.
  #[cfg(test)]
  pub(crate) fn count_requested(&self) -> usize {
    self.requested
  }

  /// Takes estimates finished since the last call, then starts one job for new requests once the estimator is read, so
  /// a request is answered on a later frame than it was made. Without an estimator, answers each request at once with
  /// `None`.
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
            let _ = sender.send(
              requests
                .iter()
                .map(|request| ObjectEstimate {
                  key: request.key,
                  transform: request.transform,
                  estimate: Some(Self::estimate(&estimator, request)),
                })
                .collect(),
            );
          });
        }
        None => taken.extend(requests.iter().map(|request| ObjectEstimate {
          key: request.key,
          transform: request.transform,
          estimate: None,
        })),
      }
    }

    taken
  }

  /// Estimates lighting at the sphere `request` places, as for spawn objects: at its engine-space centre and placed
  /// radius.
  fn estimate(estimator: &HemiEstimator, request: &EstimateRequest) -> HemiEstimate {
    let centre: Vec3 = EngineSpace::mirror(request.transform.transform_point3(request.sphere.truncate()));
    let scale: f32 = request
      .transform
      .x_axis
      .truncate()
      .length()
      .max(request.transform.y_axis.truncate().length())
      .max(request.transform.z_axis.truncate().length());

    estimator.estimate(&Vector3d::from(centre), request.sphere.w * scale)
  }
}
