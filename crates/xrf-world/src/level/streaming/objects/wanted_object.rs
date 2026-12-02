use xrf_renderer::{StaticModelPlace, StaticObjectProxy};
use xrf_renderer_core::ProxyHandle;

use crate::host::object::world_object_key::WorldObjectKey;
use crate::level::streaming::objects::lighting::object_lighting::ObjectLighting;
use crate::level::streaming::objects::models::model_name::ModelName;

/// Object its origin wants in the scene: key, model, placement, lighting progress, and handle while placed.
#[derive(Debug)]
pub(crate) struct WantedObject {
  pub key: WorldObjectKey,
  pub model: ModelName,
  /// Transform, settled lighting and group; `object` is the pick and hiding name.
  pub place: StaticModelPlace,
  pub lighting: ObjectLighting,
  /// Scene handle while placed.
  pub standing: Option<ProxyHandle<StaticObjectProxy>>,
}
