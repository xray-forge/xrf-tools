use xrf_material::XraySurfaceDescriptor;
use xrf_math::glam::Mat4;
use xrf_renderer_contract::{StaticLayout, StaticSector, read_pods};
use xrf_visual::{SectorGeometry, SectorInstanceGroup, SectorPackage, SectorProgressive};

use crate::scene::static_scene::draw::slot::static_row::StaticRow;
use crate::scene::static_scene::draw::slot::static_slot::StaticSlot;
use crate::scene::static_scene::draw::slot::static_slot_draw::StaticSlotDraw;
use crate::scene::static_scene::draw::slot::static_slot_info::StaticSlotInfo;
use crate::scene::static_scene::draw::static_batch::StaticBatch;
use crate::scene::static_scene::draw::static_class::StaticClass;
use crate::scene::static_scene::draw::static_material_type::StaticMaterialType;
use crate::scene::static_scene::geometry::geometry_clusters::GeometryClusters;
use crate::scene::static_scene::geometry::static_geometry_base::StaticGeometryBase;
use crate::scene::static_scene::item::static_item_context::StaticItemContext;
use crate::scene::static_scene::item::static_scene_writer::StaticSceneWriter;
use crate::scene::static_scene::item::static_staged_sector::StaticStagedSector;
use crate::scene::static_scene::item::static_swaying_place::StaticSwayingPlace;
use crate::scene::static_scene::static_scene::StaticScene;
use crate::scene::static_scene::static_scene::static_band_slots::StaticBandSlots;
use crate::scene::static_scene::static_scene::static_instanced_mesh::StaticInstancedMesh;
use crate::scene::static_scene::surface::static_surface_use::StaticSurfaceUse;
use crate::scene::static_scene::trace::static_trace_geometry::StaticTraceGeometry;
use crate::scene::static_scene::trace::static_trace_group::StaticTraceGroup;

impl StaticScene {
  /// Puts a sector's instanced group, its `mesh`: its geometry once, a slot per progressive band, a place per instance
  /// and a row per instance and band, each place's sway noted into `swaying`.
  pub(super) fn put_instances<'a>(
    &mut self,
    writer: &mut StaticSceneWriter<'a>,
    swaying: &mut Vec<StaticSwayingPlace>,
    staged: &'a StaticStagedSector,
    mesh: u32,
    descriptors: &[XraySurfaceDescriptor],
    context: &mut StaticItemContext<'_>,
  ) {
    let package: &SectorPackage = &staged.package;
    let group: &SectorInstanceGroup = &package.description.instances[mesh as usize];
    let (sector, buffer): (u32, &[u8]) = (package.description.sector, &package.buffer);
    let geometry: &SectorGeometry = &group.geometry;

    if geometry.index_count == 0 || group.instance_count == 0 {
      return;
    }

    let Some(
      dressed @ StaticSurfaceUse {
        surface, class, passes, ..
      },
    ) = self.surfaces.resolve(
      writer,
      Self::level_surface(&group.surface, descriptors),
      context.textures,
      context.source,
    )
    else {
      return;
    };
    let layout: StaticLayout = StaticSector::get_instance_layout(geometry);
    let batch: StaticBatch = StaticBatch::new(layout, class, dressed.get_material_type(layout));
    let base: StaticGeometryBase = writer.put_geometry(layout, staged.get_instance(mesh));
    let info: StaticSlotInfo = StaticSlotInfo {
      sector,
      shader_id: group.surface.shader_id,
      mesh: Some(mesh),
      first_place: writer.places.len() as u32,
    };
    let SectorProgressive { windows, bands }: SectorProgressive = StaticStagedSector::list_bands(group);
    let StaticBandSlots { slots, sphere }: StaticBandSlots = Self::put_bands(
      writer,
      &base,
      &GeometryClusters::new(geometry, buffer),
      &bands,
      StaticSlotDraw {
        kind: StaticSlot::LISTED,
        batch,
        surface,
        passes,
      },
      info,
    );
    let transforms: Vec<f32> = read_pods(buffer, &group.transforms);
    let hemi: Vec<f32> = read_pods(buffer, &group.hemi);
    // Each place's impostor, in the sector's own numbering; a tree no impostor stands for has none.
    let lods: Vec<i32> = group
      .impostors
      .as_ref()
      .map_or_else(Vec::new, |it| read_pods(buffer, it));
    let impostors: u32 = writer.impostors.len() as u32;
    let instances: usize = (group.instance_count as usize).min(transforms.len() / 16);
    // Traced at its whole detail, unswayed: a reflection shows neither the coarser bands nor the sway's centimetres.
    let mut traced: Option<StaticTraceGroup> = class.is_deferred().then(|| StaticTraceGroup {
      geometry: writer.put_densities(
        StaticTraceGeometry {
          layout,
          first_index: base.index_start + bands[0].start,
          index_count: bands[0].count,
          vertex_start: base.vertex_start,
          vertex_count: geometry.vertex_count,
          surface,
          is_cut_out: class == StaticClass::CutOut,
          is_foliage: batch.material_type == StaticMaterialType::Foliage,
          first_density: 0,
        },
        staged.get_instance_densities(mesh),
      ),
      first_place: writer.places.len() as u32,
      transforms: Vec::with_capacity(instances),
    });
    let mesh: StaticInstancedMesh = StaticInstancedMesh {
      batch,
      passes,
      slots,
      windows,
      sphere,
      sway_reach: staged.get_sway_reach(mesh),
    };

    for instance in 0..instances {
      let matrix: Mat4 = Mat4::from_cols_slice(&transforms[instance * 16..][..16]);
      let hemi: (f32, f32) = (
        hemi.get(instance * 2).copied().unwrap_or(1.0),
        hemi.get(instance * 2 + 1).copied().unwrap_or(0.0),
      );
      let lod: u32 = lods
        .get(instance)
        .and_then(|it| u32::try_from(*it).ok())
        .filter(|it| *it < impostors)
        .unwrap_or(StaticRow::NO_LOD);

      mesh.put_place(writer, swaying, matrix, hemi, lod);

      if let Some(traced) = &mut traced {
        traced.transforms.push(StaticTraceGroup::pack_transform(&matrix));
      }
    }

    writer
      .trace_groups
      .extend(traced.filter(|group| !group.transforms.is_empty()));
  }
}
