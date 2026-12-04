use std::sync::Arc;

use xrf_math::glam::Mat4;
use xrf_renderer::RenderSpawnGroup;

use crate::host::object::world_object_key::WorldObjectKey;
use crate::host::object::world_object_mobility::WorldObjectMobility;

/// Object a host's provider places in a scene: key, pick name, visual, posing cycle or animation, transform, visibility
/// group and mobility.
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
  /// Whether it plays the cycles its provider names ([`crate::WorldObjectProvider::read_cycles`]), its skin kept for the
  /// renderer to pose, rather than standing in `pose`'s first frame.
  pub is_animated: bool,
  /// `XFORM` in renderer space.
  pub transform: Mat4,
  /// Spawn group deciding its visibility: category, new game release and detector reveal. `None` for objects no group
  /// holds, such as creatures, which are always shown.
  pub group: Option<RenderSpawnGroup>,
  /// Static or movable; movable objects take transform updates instead of being re-placed.
  pub mobility: WorldObjectMobility,
}
