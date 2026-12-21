use xrf_math::glam::{Mat4, UVec4, Vec4};
use xrf_renderer_contract::{RenderModel, StaticModelMobility};
use xrf_renderer_core::{ProxyHandle, Span};

use crate::scene::static_scene::draw::slot::static_row::StaticRow;
use crate::scene::static_scene::draw::static_batch::StaticBatch;
use crate::scene::static_scene::item::object::static_object_bones::StaticObjectBones;

/// Spawned object drawn as a model: its place, bone matrices when skinned or movable, and a row per model slot.
#[derive(Debug)]
pub(crate) struct StaticObjectProxy {
  /// The object, by its index among the level's spawned objects.
  pub object: u32,
  pub model: ProxyHandle<RenderModel>,
  pub place: Span,
  /// Its bone rows, when skinned or movable.
  pub bones: Option<StaticObjectBones>,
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
