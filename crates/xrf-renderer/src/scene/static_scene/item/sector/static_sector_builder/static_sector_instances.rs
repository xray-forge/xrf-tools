use xrf_math::glam::{Mat4, Vec2, Vec4};
use xrf_renderer_contract::{StaticSector, StaticVertexWords, VertexLayout, read_pods};
use xrf_visual::{SectorGeometry, SectorInstanceGroup, SectorPackage, SectorProgressive, VisualDrawRange};

use crate::scene::static_scene::draw::slot::static_row::StaticRow;
use crate::scene::static_scene::draw::slot::static_slot::StaticSlot;
use crate::scene::static_scene::draw::slot::static_slot_draw::StaticSlotDraw;
use crate::scene::static_scene::draw::slot::static_slot_info::StaticSlotInfo;
use crate::scene::static_scene::draw::slot::static_written_slot::StaticWrittenSlot;
use crate::scene::static_scene::draw::static_batch::StaticBatch;
use crate::scene::static_scene::draw::static_class::StaticClass;
use crate::scene::static_scene::geometry::geometry_clusters::GeometryClusters;
use crate::scene::static_scene::geometry::static_geometry_base::StaticGeometryBase;
use crate::scene::static_scene::geometry::static_geometry_source::StaticGeometrySource;
use crate::scene::static_scene::geometry::static_uv_density::StaticUvDensity;
use crate::scene::static_scene::item::sector::static_sector_builder::StaticSectorBuilder;
use crate::scene::static_scene::item::sector::static_sector_builder::static_band_slots::StaticBandSlots;
use crate::scene::static_scene::item::sector::static_sector_builder::static_instanced_mesh::StaticInstancedMesh;
use crate::scene::static_scene::static_scene::StaticScene;
use crate::scene::static_scene::surface::static_surface_use::StaticSurfaceUse;
use crate::scene::static_scene::trace::static_trace_geometry::StaticTraceGeometry;
use crate::scene::static_scene::trace::static_trace_group::StaticTraceGroup;
use crate::scene::texture::streaming::texture_streaming_bounds::TextureStreamingBounds;

impl StaticSectorBuilder<'_> {
  /// Appends the instanced group `mesh`: its geometry once from `source`, a slot a band, a place an instance and a row
  /// an instance and band.
  pub(super) fn put_instances(&mut self, mesh: u32, source: StaticGeometrySource<'static>) {
    let package: &SectorPackage = &self.sector.package;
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
    ) = self.use_surface(&group.surface)
    else {
      return;
    };
    let layout: VertexLayout = StaticSector::get_instance_layout(geometry);
    let batch: StaticBatch = dressed.get_batch(layout);
    let base: StaticGeometryBase = self.writer.put_geometry(layout, source);
    let info: StaticSlotInfo = StaticSlotInfo {
      sector,
      shader_id: group.surface.shader_id,
      mesh: Some(mesh),
      first_place: self.writer.places.len() as u32,
    };
    let SectorProgressive { windows, bands }: SectorProgressive = Self::list_bands(group);
    let StaticBandSlots { slots, sphere }: StaticBandSlots = self.put_bands(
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
    // Impostor of each place, in the sector's numbering, or none.
    let lods: Vec<i32> = group
      .impostors
      .as_ref()
      .map_or_else(Vec::new, |it| read_pods(buffer, it));
    let impostors: u32 = self.writer.impostors.len() as u32;
    let instances: usize = (group.instance_count as usize).min(transforms.len() / 16);
    let sway_reach: f32 = if layout == VertexLayout::Tree {
      StaticVertexWords::measure_sway_reach(geometry, buffer)
    } else {
      0.0
    };
    // Traced at full detail without sway; a few centimetres of sway or a coarser band do not show in a reflection.
    let mut traced: Option<StaticTraceGroup> = class.is_deferred().then(|| StaticTraceGroup {
      geometry: self.put_densities(
        StaticTraceGeometry {
          layout,
          first_index: base.index_start + bands[0].start,
          index_count: bands[0].count,
          vertex_start: base.vertex_start,
          vertex_count: geometry.vertex_count,
          surface,
          is_cut_out: class == StaticClass::CutOut,
          is_swaying: batch.is_swaying,
          first_density: 0,
        },
        &self.sector.instances[mesh as usize],
        bands[0].start,
      ),
      first_place: self.writer.places.len() as u32,
      transforms: Vec::with_capacity(instances),
    });
    let uv_density: Option<Vec2> = StaticUvDensity::measure(
      layout,
      &self.sector.instances[mesh as usize],
      bands[0].start,
      bands[0].count,
    );
    let mesh: StaticInstancedMesh = StaticInstancedMesh {
      batch,
      passes,
      slots,
      windows,
      sphere,
      sway_reach,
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

      mesh.put_place(&mut self.writer, &mut self.swaying, matrix, hemi, lod);

      if let Some(uv_density) = uv_density {
        let scale: f32 = StaticScene::get_scale(&matrix);

        self.streaming_bounds.push(TextureStreamingBounds {
          sphere: matrix
            .transform_point3(mesh.sphere.truncate())
            .extend(mesh.sphere.w * scale),
          uv_density: uv_density / scale,
          surface,
        });
      }

      if let Some(traced) = &mut traced {
        traced.transforms.push(StaticTraceGroup::pack_transform(&matrix));
      }
    }

    self
      .writer
      .trace_groups
      .extend(traced.filter(|group| !group.transforms.is_empty()));
  }

  /// Appends a slot for each of an instanced group's `bands`, given as index ranges, drawn as `draw`. Returns the slots
  /// with their clusters and the bands' bounding sphere in mesh space.
  fn put_bands(
    &mut self,
    base: &StaticGeometryBase,
    clusters: &GeometryClusters<'_>,
    bands: &[VisualDrawRange],
    draw: StaticSlotDraw,
    info: StaticSlotInfo,
  ) -> StaticBandSlots {
    let slots: Vec<StaticWrittenSlot> = bands
      .iter()
      .map(|band| {
        self
          .writer
          .put_slot(base, clusters.cut(band.start, band.count), draw, info)
      })
      .collect();
    let clustered: usize = slots.iter().map(|it| it.clusters.count as usize).sum();
    let sphere: Vec4 = Self::bound_spheres(&self.writer.spheres[self.writer.spheres.len() - clustered..]);

    StaticBandSlots { slots, sphere }
  }

  /// Returns the progressive bands of an instanced group, finest first, and their shared slide windows. A group without
  /// bands has one band of its whole geometry in one window.
  fn list_bands(group: &SectorInstanceGroup) -> SectorProgressive {
    match &group.progressive {
      Some(progressive) if !progressive.bands.is_empty() => SectorProgressive {
        windows: progressive.windows.max(1),
        bands: progressive.bands.clone(),
      },
      _ => SectorProgressive {
        windows: 1,
        bands: vec![VisualDrawRange {
          start: 0,
          count: group.geometry.index_count,
        }],
      },
    }
  }
}
