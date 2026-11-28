use xrf_renderer::{StaticModelPlace, StaticObjectProxy};
use xrf_renderer_core::ProxyHandle;

use crate::host::object::world_object_key::WorldObjectKey;
use crate::level::streaming::objects::lighting::object_lighting::ObjectLighting;
use crate::level::streaming::objects::models::model_name::ModelName;

/// One object its origin wants standing in the scene: its key, the model it stands as, its place, how far its
/// lighting has come, and its handle while it stands.
#[derive(Debug)]
pub(crate) struct WantedObject {
  pub key: WorldObjectKey,
  pub model: ModelName,
  /// Where it stands, how it is lit once settled, and its group; `object` is the name picks and the one-by-one hiding
  /// know it by.
  pub place: StaticModelPlace,
  pub lighting: ObjectLighting,
  /// Its handle in the scene while it stands there.
  pub standing: Option<ProxyHandle<StaticObjectProxy>>,
}
