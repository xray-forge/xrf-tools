use xrf_math::glam::{Mat4, UVec4, Vec4};
use xrf_renderer_contract::{RenderModel, StaticModelMobility};
use xrf_renderer_core::{ProxyHandle, Span};

use crate::scene::static_scene::draw::slot::static_row::StaticRow;
use crate::scene::static_scene::draw::static_list_capacities::StaticListCapacities;
use crate::scene::static_scene::item::object::static_object_bones::StaticObjectBones;

/// Spawned object drawn as a model: its place, its bone rows when skinned or movable, and a row in each model slot.
#[derive(Debug)]
pub(crate) struct StaticObjectProxy {
  /// Index among the level's spawned objects.
  pub object: u32,
  pub model: ProxyHandle<RenderModel>,
  pub place: Span,
  /// Bone rows, when skinned or movable.
  pub bones: Option<StaticObjectBones>,
  pub rows: Vec<ProxyHandle<StaticRow>>,
  /// Entries of the visible list it may need in each draw list.
  pub capacities: StaticListCapacities,
  pub transform: Mat4,
  /// Bounding sphere in renderer space at its current place.
  pub sphere: Vec4,
  pub mobility: StaticModelMobility,
  /// Hemisphere cube of the last add or lighting update, and skin words, rewritten with each transform update.
  pub cube: UVec4,
  pub skin: UVec4,
  /// Scene frame of the last transform update. The next frame settles last frame's transform onto the current one.
  pub updated_at: u64,
}
