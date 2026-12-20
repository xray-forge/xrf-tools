use xrf_math::glam::Mat4;
use xrf_renderer_contract::RenderSpawnGroup;
use xrf_visual::BoneVisibility;

use crate::host::object::world_host_attachment::WorldHostAttachment;
use crate::host::object::world_object_key::WorldObjectKey;
use crate::host::object::world_object_mobility::WorldObjectMobility;
use crate::host::object::world_object_model::WorldObjectModel;

/// Object a host's provider places in a scene: key, pick name, model, transform, bones shown, visibility group and
/// mobility.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldHostObject {
  pub key: WorldObjectKey,
  /// Name for picks and individual hiding (`WorldToggles::hidden_spawn_objects`), unique among the provider's current
  /// objects; a level's spawn uses each object's index.
  pub pick: u32,
  /// The model it stands as.
  pub model: WorldObjectModel,
  /// `XFORM` in renderer space: from the world, from the eye for a first-person object, or from its parent's bone when
  /// attached.
  pub transform: Mat4,
  /// The parent bone it hangs from, which places it in the parent's space; the parent's mobility applies.
  pub attachment: Option<WorldHostAttachment>,
  /// Bones of a skinned visual shown or hidden with everything under them, set in order over its every bone shown, as
  /// [`xrf_visual::AnimatedSkeleton::list_hidden_bones`] reads them; empty for every bone shown. A change re-places it.
  pub bone_visibility: Vec<BoneVisibility>,
  /// Spawn group deciding its visibility: category, new game release and detector reveal. `None` for objects no group
  /// holds, such as creatures, which are always shown.
  pub group: Option<RenderSpawnGroup>,
  /// Static, movable or first person; the latter two take transform updates instead of being re-placed. An attached
  /// object takes its parent's.
  pub mobility: WorldObjectMobility,
}
