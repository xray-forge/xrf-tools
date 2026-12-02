use std::sync::Arc;

use xrf_math::glam::Mat4;
use xrf_renderer::RenderSpawnGroup;

use crate::host::object::world_object_key::WorldObjectKey;
use crate::host::object::world_object_mobility::WorldObjectMobility;

/// One object a host's feed stands in a scene: its key, the name picks know it by, the visual it stands as and the
/// cycle posing it, where, the group showing it, if one does, and whether it is static or movable.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldFedObject {
  pub key: WorldObjectKey,
  /// What a pick and the one-by-one hiding of spawned objects name it by (`WorldToggles::hidden_spawn_objects`), unique
  /// among the objects the feed stands at once; a level's own spawn names each object by its index.
  pub pick: u32,
  /// The visual it stands as, by the name [`crate::WorldLevelSource::read_spawn_models`] reads it by. The world
  /// compares it by pointer before it compares the text, so a feed handing out one `Arc` a visual compares cheaply.
  pub visual: Arc<str>,
  /// The cycle whose first frame poses its visual, as [`crate::WorldLevelSource::read_spawn_models`] takes it; none
  /// for the visual's own `idle`. A visual posed by two cycles stands as two models.
  pub pose: Option<Arc<str>>,
  /// Its `XFORM`, in renderer space.
  pub transform: Mat4,
  /// Its category, whether a new game releases it, and whether a detector must reveal it, which a view shows it by;
  /// none for an object no spawn group holds, as a creature, which always stands.
  pub group: Option<RenderSpawnGroup>,
  /// Whether it is static or movable: a movable one takes a transform update where its transform changes, never stood
  /// again.
  pub mobility: WorldObjectMobility,
}
