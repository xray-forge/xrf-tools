use xrf_math::glam::Vec4;
use xrf_renderer_contract::{StaticMeshCluster, VertexLayout};
use xrf_visual::{SectorDescription, SectorSection};

use crate::scene::static_scene::draw::slot::static_slot::StaticSlot;
use crate::scene::static_scene::draw::slot::static_slot_draw::StaticSlotDraw;
use crate::scene::static_scene::draw::slot::static_slot_info::StaticSlotInfo;
use crate::scene::static_scene::draw::slot::static_written_slot::StaticWrittenSlot;
use crate::scene::static_scene::draw::static_batch::StaticBatch;
use crate::scene::static_scene::draw::static_class::StaticClass;
use crate::scene::static_scene::draw::static_sight::StaticSight;
use crate::scene::static_scene::draw::static_sight_sphere::StaticSightSphere;
use crate::scene::static_scene::geometry::geometry_clusters::GeometryClusters;
use crate::scene::static_scene::geometry::static_geometry_base::StaticGeometryBase;
use crate::scene::static_scene::geometry::static_geometry_source::StaticGeometrySource;
use crate::scene::static_scene::geometry::static_uv_density::StaticUvDensity;
use crate::scene::static_scene::item::sector::static_sector_builder::StaticSectorBuilder;
use crate::scene::static_scene::item::static_sorted_run::StaticSortedRun;
use crate::scene::static_scene::surface::static_surface_use::StaticSurfaceUse;
use crate::scene::static_scene::trace::static_trace_geometry::StaticTraceGeometry;
use crate::scene::texture::streaming::texture_streaming_bounds::TextureStreamingBounds;

impl StaticSectorBuilder<'_> {
  /// Appends the sector's baked sections, each a single draw, with their `geometry`.
  pub(super) fn put_sections(&mut self, geometry: StaticGeometrySource<'static>) {
    let description: &SectorDescription = &self.sector.package.description;

    if description.sections.is_empty() || description.geometry.index_count == 0 {
      return;
    }

    let base: StaticGeometryBase = self.writer.put_geometry(VertexLayout::Baked, geometry);
    let clusters: GeometryClusters<'_> = GeometryClusters::new(&description.geometry, &self.sector.package.buffer);

    for section in &description.sections {
      // Skips a section past the sector's indices, which would draw another sector's or read past the buffer.
      if section
        .draw
        .start
        .checked_add(section.draw.count)
        .is_none_or(|end| end > description.geometry.index_count)
      {
        log::warn!(
          "Sector {} draws {} indices from {}, past its {}; the section is left out",
          description.sector,
          section.draw.count,
          section.draw.start,
          description.geometry.index_count
        );

        continue;
      }

      self.put_section(section, &base, &clusters);
    }
  }

  /// Appends a baked section with a surface that is drawn: its slot, how it sorts and is seen, and its traced geometry.
  fn put_section(&mut self, section: &SectorSection, base: &StaticGeometryBase, clusters: &GeometryClusters<'_>) {
    let description: &SectorDescription = &self.sector.package.description;
    let Some(StaticSurfaceUse {
      surface,
      class,
      material_type,
      passes,
      ..
    }) = self.use_surface(&section.surface)
    else {
      return;
    };
    let batch: StaticBatch = StaticBatch::new(VertexLayout::Baked, class, material_type);
    let cut: Vec<StaticMeshCluster> = clusters.cut(section.draw.start, section.draw.count);
    let cluster_spheres: Vec<Vec4> = cut.iter().map(|cluster| cluster.sphere).collect();
    let sphere: Vec4 = Self::bound_spheres(&cluster_spheres);

    self.sections.push(sphere);
    self.streaming_bounds.extend(cut.iter().filter_map(|cluster| {
      Some(TextureStreamingBounds {
        sphere: cluster.sphere,
        uv_density: StaticUvDensity::measure(
          VertexLayout::Baked,
          &self.sector.baked,
          cluster.first_index,
          cluster.triangles * 3,
        )?,
        surface,
      })
    }));

    let written: StaticWrittenSlot = self.writer.put_slot(
      base,
      cut,
      StaticSlotDraw {
        kind: StaticSlot::SINGLE,
        batch,
        surface,
        passes,
      },
      StaticSlotInfo {
        sector: description.sector,
        shader_id: section.surface.shader_id,
        mesh: None,
        first_place: 0,
      },
    );

    for list in batch.list_draw_lists(passes) {
      self.writer.capacities.put(list, written.clusters.count);
    }

    if class == StaticClass::Sorted {
      self.writer.sorted_runs.push(StaticSortedRun {
        sphere,
        place: None,
        layout: VertexLayout::Baked,
        clusters: written.clusters,
      });
    }

    let sight: StaticSight = StaticSight::of(class, passes);

    // Cluster spheres fit a wide lake or a building's windows far tighter than the section's sphere.
    if !sight.is_empty() {
      self.writer.sights.extend(
        cluster_spheres
          .into_iter()
          .map(|sphere| StaticSightSphere { sphere, sight }),
      );
    }

    if class.is_deferred() {
      let traced: StaticTraceGeometry = self.put_densities(
        StaticTraceGeometry {
          layout: VertexLayout::Baked,
          first_index: base.index_start + section.draw.start,
          index_count: section.draw.count,
          vertex_start: base.vertex_start,
          vertex_count: description.geometry.vertex_count,
          surface,
          is_cut_out: class == StaticClass::CutOut,
          is_swaying: false,
          first_density: 0,
        },
        &self.sector.baked,
        section.draw.start,
      );

      self.writer.trace_geometries.push(traced);
    }
  }
}
