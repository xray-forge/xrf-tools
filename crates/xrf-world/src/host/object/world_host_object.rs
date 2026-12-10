use std::sync::Arc;

use xrf_math::glam::Mat4;
use xrf_renderer_contract::RenderSpawnGroup;
use xrf_visual::BoneVisibility;

use crate::host::object::world_host_attachment::WorldHostAttachment;
use crate::host::object::world_object_key::WorldObjectKey;
use crate::host::object::world_object_mobility::WorldObjectMobility;

/// Object a host's provider places in a scene: key, pick name, visual, posing cycle or animation, transform, bones
/// shown, visibility group and mobility.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldHostObject {
  pub key: WorldObjectKey,
  /// Name for picks and individual hiding (`WorldToggles::hidden_spawn_objects`), unique among the provider's current
  /// objects; a level's spawn uses each object's index.
  pub pick: u32,
  /// Visual name, as [`crate::WorldLevelSource::read_spawn_models`] reads it. Compared by pointer before text, so
  /// sharing one `Arc` per visual is cheap.
  pub visual: Arc<str>,
  /// Cycle whose first frame poses the visual ([`crate::WorldLevelSource::read_spawn_models`]); `None` for `idle`. One
  /// visual in two poses is two models.
  pub pose: Option<Arc<str>>,
  /// Whether it plays the cycles its provider names ([`crate::WorldObjectFrame::cycles`]), its skin kept for the
  /// renderer to pose, rather than standing in `pose`'s first frame.
  pub is_animated: bool,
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
