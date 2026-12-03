use xrf_math::glam::{Mat4, UVec4, Vec4};
use xrf_renderer_core::{ProxyHandle, Span};

use crate::host::level::spawn::model::static_model_mobility::StaticModelMobility;
use crate::scene::static_scene::draw::slot::static_row::StaticRow;
use crate::scene::static_scene::draw::static_batch::StaticBatch;
use crate::scene::static_scene::item::model::static_model_proxy::StaticModelProxy;

/// Spawned object drawn as a model: its place, bone matrices when skinned or movable, and a row per model slot.
#[derive(Debug)]
pub struct StaticObjectProxy {
  /// The object, by its index among the level's spawned objects.
  pub object: u32,
  pub model: ProxyHandle<StaticModelProxy>,
  pub place: Span,
  /// Bone arena rows and bone count: this and last frame's matrices, three rows per bone, when skinned; then, when
  /// movable, last frame's transform as three more rows.
  pub bones: Option<(Span, u32)>,
  pub rows: Vec<ProxyHandle<StaticRow>>,
  /// Entries of the visible list it may need a batch.
  pub capacities: [u32; StaticBatch::LIST_COUNT],
  pub transform: Mat4,
  /// Its bounding sphere in renderer space, as its model stands in its place.
  pub sphere: Vec4,
  pub mobility: StaticModelMobility,
  /// Place's hemisphere cube, as the last add or lighting update wrote it, and skin words: both rewritten with the
  /// transform on its updates.
  pub cube: UVec4,
  pub skin: UVec4,
  /// Scene frame of the last transform update; the following frame settles last frame's transform onto the current one.
  pub updated_at: u64,
}
