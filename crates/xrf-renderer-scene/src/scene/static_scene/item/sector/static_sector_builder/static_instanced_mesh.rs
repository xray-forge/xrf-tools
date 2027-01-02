use xrf_math::glam::{UVec4, Vec3, Vec4};
use xrf_renderer_contract::StaticSectorPlace;

use crate::scene::static_scene::draw::slot::static_row::StaticRow;
use crate::scene::static_scene::draw::slot::static_written_slot::StaticWrittenSlot;
use crate::scene::static_scene::draw::static_batch::StaticBatch;
use crate::scene::static_scene::draw::static_class::StaticClass;
use crate::scene::static_scene::draw::static_sight::StaticSight;
use crate::scene::static_scene::draw::static_sight_sphere::StaticSightSphere;
use crate::scene::static_scene::item::static_place::StaticPlace;
use crate::scene::static_scene::item::static_scene_writer::StaticSceneWriter;
use crate::scene::static_scene::item::static_sorted_run::StaticSortedRun;
use crate::scene::static_scene::item::static_swaying_place::StaticSwayingPlace;
use crate::scene::static_scene::static_scene::StaticScene;

/// Mesh of a sector as its places draw it.
pub(super) struct StaticInstancedMesh {
  pub(super) batch: StaticBatch,
  /// Surface passes of its surface.
  pub(super) passes: u32,
  /// Slot and clusters of each detail band, finest first.
  pub(super) slots: Vec<StaticWrittenSlot>,
  /// Steps of detail that its bands divide.
  pub(super) windows: u32,
  /// Bounding sphere in mesh space.
  pub(super) sphere: Vec4,
  /// Farthest reach of its vertices from its foot, weighted by rigidity; zero for one that does not sway.
  pub(super) sway_reach: f32,
}

impl StaticInstancedMesh {
  /// Appends a place where the mesh stands, and a row a band under the impostor `lod`. A swaying one is added to
  /// `swaying`.
  pub(super) fn put_place(
    &self,
    writer: &mut StaticSceneWriter<'_>,
    swaying: &mut Vec<StaticSwayingPlace>,
    StaticSectorPlace {
      transform,
      sky_visibility_scale,
      sky_visibility_offset,
      ..
    }: &StaticSectorPlace,
    lod: u32,
  ) {
    let place: u32 = writer.places.len() as u32;
    let scale: f32 = StaticScene::get_scale(transform);
    let center: Vec3 = transform.transform_point3(self.sphere.truncate());
    let sphere: Vec4 = center.extend(self.sphere.w * scale);
    let sight: StaticSight = StaticSight::of(self.batch.class, self.passes);

    if self.sway_reach > 0.0 {
      swaying.push(StaticSwayingPlace {
        sphere,
        reach: self.sway_reach * scale,
      });
    }

    if !sight.is_empty() {
      writer.sights.push(StaticSightSphere { sphere, sight });
    }

    // A strictly sorted mesh is drawn place by place, back to front, at full detail.
    if self.batch.class == StaticClass::Sorted
      && let Some(finest) = self.slots.first()
    {
      writer.sorted_runs.push(StaticSortedRun {
        sphere,
        place: Some(place),
        layout: self.batch.layout,
        clusters: finest.clusters,
      });
    }

    writer.places.push(StaticPlace {
      transform: *transform,
      info: Vec4::new(
        *sky_visibility_scale,
        *sky_visibility_offset,
        if lod == StaticRow::NO_LOD { -1.0 } else { lod as f32 },
        scale,
      ),
      cube: UVec4::ZERO,
      skin: UVec4::ZERO,
    });

    for (band, written) in self.slots.iter().enumerate() {
      writer.rows.push(StaticRow {
        sphere,
        place,
        slot: written.slot,
        lod,
        band: StaticRow::pack_band(band as u32, self.slots.len() as u32, self.windows),
      });

      for list in self.batch.list_draw_lists(self.passes) {
        writer.capacities.put(list, written.clusters.count);
      }
    }
  }
}
