use xrf_math::glam::{Mat4, UVec4, Vec4};
use xrf_renderer_core::{ProxyHandle, Span};

use crate::host::level::spawn::model::static_model_mobility::StaticModelMobility;
use crate::scene::static_scene::draw::slot::static_row::StaticRow;
use crate::scene::static_scene::draw::static_batch::StaticBatch;
use crate::scene::static_scene::item::model::static_model_proxy::StaticModelProxy;

/// One spawned object standing as a model: its place, its bone matrices where its model is skinned or it is movable,
/// and a row a slot of its model.
#[derive(Debug)]
pub struct StaticObjectProxy {
  /// The object, by its index among the level's spawned objects.
  pub object: u32,
  pub model: ProxyHandle<StaticModelProxy>,
  pub place: Span,
  /// Its rows of the bones arena and how many bones its model has: this frame's matrices and the last's, three rows a
  /// bone, where it is skinned; then, where it is movable, the last frame's transform as three rows more.
  pub bones: Option<(Span, u32)>,
  pub rows: Vec<ProxyHandle<StaticRow>>,
  /// Entries of the visible list it may need a batch.
  pub capacities: [u32; StaticBatch::LIST_COUNT],
  pub transform: Mat4,
  /// Its bounding sphere in renderer space, as its model stands in its place.
  pub sphere: Vec4,
  pub mobility: StaticModelMobility,
  /// Its place's hemisphere cube and skin words, as written, which a transform update writes again beside its
  /// transform.
  pub cube: UVec4,
  pub skin: UVec4,
  /// The scene's frame its transform was last updated in, which settles its last frame's transform onto its own the
  /// frame after.
  pub updated_at: u64,
}
