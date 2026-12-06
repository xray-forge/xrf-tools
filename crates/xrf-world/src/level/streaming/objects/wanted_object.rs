use xrf_math::glam::Vec3;
use xrf_renderer::{StaticModelPlace, StaticObjectProxy};
use xrf_renderer_core::ProxyHandle;
use xrf_visual::BoneVisibility;

use crate::host::object::world_host_attachment::WorldHostAttachment;
use crate::host::object::world_object_key::WorldObjectKey;
use crate::level::streaming::objects::lighting::object_lighting::ObjectLighting;
use crate::level::streaming::objects::models::model_name::ModelName;

/// Object its origin wants in the scene: key, model, placement, lighting progress, and handle while placed.
#[derive(Debug)]
pub(crate) struct WantedObject {
  pub key: WorldObjectKey,
  pub model: ModelName,
  /// Transform, drawn lighting and group; `object` is the pick and hiding name.
  pub place: StaticModelPlace,
  pub lighting: ObjectLighting,
  /// Latest settled lighting, which the drawn one blends toward.
  pub estimate: Option<([f32; 6], f32)>,
  /// Where its latest lighting estimate was requested, in renderer space.
  pub estimated_at: Vec3,
  /// Scene handle while placed.
  pub standing: Option<ProxyHandle<StaticObjectProxy>>,
  /// The parent bone it hangs from, its transform then from that bone; it stands only once its parent does.
  pub attachment: Option<WorldHostAttachment>,
  /// The bones shown or hidden over its skinned visual's, in order; empty for every bone shown.
  pub bone_visibility: Vec<BoneVisibility>,
}
