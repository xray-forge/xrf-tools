use std::sync::Arc;
use std::sync::mpsc::Sender;

use xrf_collections::HashMap;
use xrf_math::Vector3d;
use xrf_math::glam::{Vec3, Vec4};
use xrf_renderer_contract::{EngineSpace, StaticObjectHemisphere};
use xrf_streaming::{LoadPriority, LoadWorkers, LoaderReceiver};
use xrf_visual::{HemiEstimate, HemiEstimator};

use crate::host::object::world_object_model::WorldObjectModel;
use crate::host::world_level_read::WorldLevelRead;
use crate::host::world_level_source::WorldLevelSource;
use crate::level::loading::loader_once::LoaderOnce;
use crate::level::streaming::objects::lighting::estimate_request::EstimateRequest;
use crate::level::streaming::objects::lighting::object_estimate::ObjectEstimate;
use crate::level::streaming::objects::lighting::object_lighting::ObjectLighting;
use crate::level::streaming::objects::models::object_model::ObjectModel;
use crate::level::streaming::objects::wanted_object::WantedObject;

/// Estimates object lighting on the workers, for spawned and hosted objects alike: reads the level's estimator once
/// (`CROS_impl`), then runs each frame's requests in one job. Requests wait for the estimator here, on the render
/// thread, so no worker sleeps on the level's collision while it builds.
pub(crate) struct ObjectEstimates {
  workers: LoadWorkers,
  /// Pending estimator read, taken once.
  reading: LoaderOnce<Arc<HemiEstimator>>,
  /// Level estimator once read; `None` when unreadable or the source has no level, leaving objects to `fallback`.
  estimator: Option<Arc<HemiEstimator>>,
  /// The source's lighting for objects no level estimator lights ([`WorldLevelSource::get_fallback_hemisphere`]).
  fallback: Option<StaticObjectHemisphere>,
  /// Requests since the last job started.
  requests: Vec<EstimateRequest>,
  sender: Sender<Vec<ObjectEstimate>>,
  receiver: LoaderReceiver<Vec<ObjectEstimate>>,
  /// Requests made so far, which numbers the next.
  requested: u32,
}

impl ObjectEstimates {
  /// How far a movable object moves from where its lighting was estimated before it is estimated again, in metres.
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

  /// Requests the lighting of `object` where it stands now, with its model's `sphere`, answered by a later
  /// [`Self::take`] under the number returned.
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

  /// Forgets the requests not started and the answers on their way, keeping the estimator: the objects they were for
  /// are gone, and a key can name another object from now on.
  pub(crate) fn clear(&mut self) {
    let (sender, receiver) = LoaderReceiver::channel();

    self.requests.clear();
    self.sender = sender;
    self.receiver = receiver;
  }

  /// Requests a settled object's lighting again once it stands `RELIGHT_DISTANCE` or more from where it was last
  /// estimated, one request at a time; its drawn lighting stays until the answer. A first-person object takes none,
  /// nor one whose model is not in the scene.
  pub(crate) fn relight(&mut self, object: &mut WantedObject, models: &HashMap<WorldObjectModel, ObjectModel>) {
    let distance: f32 = object.place.transform.w_axis.truncate().distance(object.estimated_at);

    if object.is_first_person() || object.lighting != ObjectLighting::Settled || distance < Self::RELIGHT_DISTANCE {
      return;
    }

    if let Some(ObjectModel::Posted { sphere, .. }) = models.get(&object.model) {
      object.lighting = ObjectLighting::Updating(self.request(object, *sphere));
    }
  }

  /// Returns the number of requests made so far.
  #[cfg(test)]
  pub(crate) fn count_requested(&self) -> u32 {
    self.requested
  }

  /// Takes estimates finished since the last call, then starts one job for new requests once the estimator is read, so
  /// a request is answered on a later frame than it was made. Without an estimator, answers each request at once with
  /// the fallback.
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

  /// Estimates lighting at the sphere `request` places, at its engine-space centre and placed radius, in renderer
  /// space.
  fn estimate(estimator: &HemiEstimator, request: &EstimateRequest) -> StaticObjectHemisphere {
    let centre: Vec3 = EngineSpace::mirror(request.transform.transform_point3(request.sphere.truncate()));
    let scale: f32 = request
      .transform
      .x_axis
      .truncate()
      .length()
      .max(request.transform.y_axis.truncate().length())
      .max(request.transform.z_axis.truncate().length());

    let estimate: HemiEstimate = estimator.estimate(&Vector3d::from(centre), request.sphere.w * scale);

    StaticObjectHemisphere {
      cube: estimate.cube.to_renderer_space().faces,
      sky: estimate.sky,
    }
  }
}
