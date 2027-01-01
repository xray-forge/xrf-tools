use xrf_math::glam::Mat4;
use xrf_visual::BoneVisibility;

use crate::host::object::world_host_attachment::WorldHostAttachment;
use crate::host::object::world_object_key::WorldObjectKey;
use crate::host::object::world_object_mobility::WorldObjectMobility;
use crate::host::object::world_object_model::WorldObjectModel;
use crate::host::spawn::world_spawn_group::WorldSpawnGroup;

/// Object a host's provider places in a scene.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldHostObject {
  pub key: WorldObjectKey,
  /// Number used for picks and individual hiding (`WorldToggles::hidden_spawn_objects`), unique among the provider's
  /// current objects; a level's spawn uses each object's index.
  pub pick: u32,
  /// Model the object is drawn as.
  pub model: WorldObjectModel,
  /// `XFORM` in renderer space, relative to the world, to the eye for a first-person object, or to the parent's bone
  /// when attached.
  pub transform: Mat4,
  /// Parent bone the object is attached to, if any.
  pub attachment: Option<WorldHostAttachment>,
  /// Bones of a skinned visual shown or hidden with their descendants, applied in order as
  /// [`xrf_visual::AnimatedSkeleton::list_hidden_bones`] reads them; empty shows every bone. A change re-places the
  /// object.
  pub bone_visibility: Vec<BoneVisibility>,
  /// Spawn group that decides visibility: category, new game release and detector reveal. `None` for objects outside
  /// any group, such as creatures, which are always shown.
  pub group: Option<WorldSpawnGroup>,
  /// Mobility: movable and first-person objects take transform updates instead of being re-placed. An attached object
  /// follows its bone, so a static one is drawn as movable.
  pub mobility: WorldObjectMobility,
}
