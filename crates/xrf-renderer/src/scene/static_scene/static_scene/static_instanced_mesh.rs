use xrf_math::glam::{Mat4, UVec4, Vec3, Vec4};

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

/// The mesh of a sector's instanced group as put into the scene, which each of its instances stands as.
pub(super) struct StaticInstancedMesh {
  pub(super) batch: StaticBatch,
  /// Its surface's passes.
  pub(super) passes: u32,
  /// The slot of each of its progressive bands, finest first, and its clusters.
  pub(super) slots: Vec<StaticWrittenSlot>,
  /// The slide windows its bands share.
  pub(super) windows: u32,
  /// Its bounding sphere in its own space.
  pub(super) sphere: Vec4,
  /// How far its vertices reach from its foot, each weighted by its rigidity; nought for one that does not sway.
  pub(super) sway_reach: f32,
}

impl StaticInstancedMesh {
  /// Puts an instance of it where `matrix` stands it: its place, lit by its hemisphere's scale and bias, and a row a
  /// band, under the impostor `lod` names; its sway is noted into `swaying`.
  pub(super) fn put_place(
    &self,
    writer: &mut StaticSceneWriter<'_>,
    swaying: &mut Vec<StaticSwayingPlace>,
    matrix: Mat4,
    (hemi_scale, hemi_bias): (f32, f32),
    lod: u32,
  ) {
    let place: u32 = writer.places.len() as u32;
    let scale: f32 = StaticScene::get_scale(&matrix);
    let center: Vec3 = matrix.transform_point3(self.sphere.truncate());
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

    // A strictly sorted mesh is drawn place by place back to front, at its whole detail.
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
      transform: matrix,
      info: Vec4::new(
        hemi_scale,
        hemi_bias,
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
        writer.capacities[list] += written.clusters.count;
      }
    }
  }
}
