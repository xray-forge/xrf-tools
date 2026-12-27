use xrf_error::{XrfError, XrfResult};
use xrf_material::XraySurfaceDescriptor;
use xrf_math::glam::{Vec3, Vec4};
use xrf_math::{Aabb, Vector3d};
use xrf_renderer_contract::{RenderSector, StaticLayout, StaticMeshCluster};
use xrf_renderer_core::ProxyHandle;
use xrf_visual::{SectorPackage, SectorSection, SectorSurface, VisualDrawRange};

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
use crate::scene::static_scene::geometry::static_spans::StaticSpans;
use crate::scene::static_scene::item::static_item_context::StaticItemContext;
use crate::scene::static_scene::item::static_scene_writer::StaticSceneWriter;
use crate::scene::static_scene::item::static_sector_proxy::StaticSectorProxy;
use crate::scene::static_scene::item::static_sorted_run::StaticSortedRun;
use crate::scene::static_scene::item::static_staged_sector::StaticStagedSector;
use crate::scene::static_scene::item::static_swaying_place::StaticSwayingPlace;
use crate::scene::static_scene::static_scene::StaticScene;
use crate::scene::static_scene::static_scene::static_band_slots::StaticBandSlots;
use crate::scene::static_scene::surface::build::static_surface_ask::StaticSurfaceAsk;
use crate::scene::static_scene::surface::static_surface_key::StaticSurfaceKey;
use crate::scene::static_scene::surface::static_surface_use::StaticSurfaceUse;
use crate::scene::static_scene::trace::static_trace_geometry::StaticTraceGeometry;

impl StaticScene {
  /// Adds a staged sector at the handle the world allocated: its baked sections as single draws and its tree groups as
  /// rows, with the geometry copied on the GPU from its staging buffer.
  ///
  /// # Errors
  ///
  /// Returns an error when the handle is taken or a buffer would outgrow the device's limit; the sector is then not
  /// added, but its surfaces and texture slots stay.
  pub(crate) fn add_sector(
    &mut self,
    context: &mut StaticItemContext<'_>,
    descriptors: &[XraySurfaceDescriptor],
    handle: ProxyHandle<RenderSector>,
    staged: &StaticStagedSector,
  ) -> XrfResult {
    if self.sectors.is_held(handle) {
      return Err(XrfError::invalid(format!(
        "Sector posted at {handle:?}, which holds one already"
      )));
    }

    let package: &SectorPackage = &staged.package;
    let mut writer: StaticSceneWriter<'_> = StaticSceneWriter::default();
    let mut swaying: Vec<StaticSwayingPlace> = Vec::new();
    let description = &package.description;
    let buffer: &[u8] = &package.buffer;
    let sections: Vec<Vec4> = {
      xrf_profiler::scope!("put sections");

      self.put_sections(&mut writer, context, descriptors, staged)
    };

    {
      xrf_profiler::scope!("put instances");

      if let Some(impostors) = &description.impostors {
        self.put_impostors(&mut writer, impostors, buffer, context);
      }

      for mesh in 0..description.instances.len() as u32 {
        self.put_instances(&mut writer, &mut swaying, staged, mesh, descriptors, context);
      }
    }

    {
      xrf_profiler::scope!("put surfaces");

      self
        .surfaces
        .put(context.device, context.queue, context.encoder, &writer);
    }

    self.cull.check_capacities(context.device, &writer.capacities)?;

    let spans: StaticSpans = {
      xrf_profiler::scope!("write geometry");

      let spans: StaticSpans = self.geometry.allocate(context.device, context.queue, &writer)?;

      writer.relocate(&spans);
      self.geometry.write(&spans, &writer);

      for row in &writer.rows {
        self.geometry.add_row(*row);
      }

      spans
    };

    let standing: Vec<Vec4> = writer
      .rows
      .iter()
      .map(|row| row.sphere)
      .chain(writer.impostors.iter().map(|impostor| impostor.sphere))
      .filter(|it| it.w >= 0.0)
      .collect();
    let bounds: Option<Aabb> = Self::bound_sector(&description.sections, &standing);
    let sphere: Vec4 = Self::bound_spheres(
      &sections
        .into_iter()
        .filter(|it| it.w >= 0.0)
        .chain(standing)
        .collect::<Vec<Vec4>>(),
    );

    self.cull.add_capacities(&writer.capacities);
    self.sway_reach = swaying.iter().map(|place| place.reach).fold(self.sway_reach, f32::max);
    self.swaying.extend(swaying);
    self.note_change(sphere, true);

    self.sectors.insert(
      handle,
      StaticSectorProxy {
        bounds,
        sector: description.sector,
        spans,
        slot_infos: writer.slot_infos,
        cluster_slots: writer.cluster_slots,
        impostor_shaders: writer.impostor_shaders,
        trace_geometries: writer.trace_geometries,
        trace_groups: writer.trace_groups,
        sorted_runs: writer.sorted_runs,
        sights: writer.sights,
      },
    );

    Ok(())
  }

  /// Returns a box around a sector's baked `sections`, each by its own extent, and the spheres in `standing`, `None` for
  /// neither.
  fn bound_sector(sections: &[SectorSection], standing: &[Vec4]) -> Option<Aabb> {
    sections
      .iter()
      .filter_map(|section| section.bounds.as_ref())
      .map(|bounds| bounds.bounding_box)
      .chain(standing.iter().map(|sphere| Aabb {
        min: Vector3d::from(sphere.truncate() - sphere.w),
        max: Vector3d::from(sphere.truncate() + sphere.w),
      }))
      .reduce(|held, other| held.merge(&other))
  }

  pub(super) fn find_sector(&self, sector: u32) -> Option<&StaticSectorProxy> {
    self.sectors.as_slice().iter().find(|it| it.sector == sector)
  }

  /// Appends a sector's baked sections, each a single draw, and returns their world spheres.
  fn put_sections<'a>(
    &mut self,
    writer: &mut StaticSceneWriter<'a>,
    context: &mut StaticItemContext<'_>,
    descriptors: &[XraySurfaceDescriptor],
    staged: &'a StaticStagedSector,
  ) -> Vec<Vec4> {
    let description = &staged.package.description;
    let buffer: &[u8] = &staged.package.buffer;
    let mut sections: Vec<Vec4> = Vec::new();

    if !description.sections.is_empty() && description.geometry.index_count > 0 {
      let base: StaticGeometryBase = writer.put_geometry(StaticLayout::Baked, staged.get_baked());
      let clusters: GeometryClusters<'_> = GeometryClusters::new(&description.geometry, buffer);

      for (index, section) in description.sections.iter().enumerate() {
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

        let Some(StaticSurfaceUse {
          surface,
          class,
          material_type,
          passes,
          ..
        }) = self.surfaces.resolve(
          writer,
          Self::level_surface(&section.surface, descriptors),
          context.textures,
          context.source,
        )
        else {
          continue;
        };
        let batch: StaticBatch = StaticBatch::new(StaticLayout::Baked, class, material_type);
        let cut: Vec<StaticMeshCluster> = clusters.cut(section.draw.start, section.draw.count);
        let cluster_spheres: Vec<Vec4> = cut.iter().map(|cluster| cluster.sphere).collect();
        let sphere: Vec4 = Self::bound_spheres(&cluster_spheres);

        sections.push(sphere);
        let written: StaticWrittenSlot = writer.put_slot(
          &base,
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
          writer.capacities[list] += written.clusters.count;
        }

        if class == StaticClass::Sorted {
          writer.sorted_runs.push(StaticSortedRun {
            sphere,
            place: None,
            layout: StaticLayout::Baked,
            clusters: written.clusters,
          });
        }

        let sight: StaticSight = StaticSight::of(class, passes);

        // Cluster spheres fit a wide lake or a building's windows far tighter than the section's sphere.
        if !sight.is_empty() {
          writer.sights.extend(
            cluster_spheres
              .into_iter()
              .map(|sphere| StaticSightSphere { sphere, sight }),
          );
        }

        if class.is_deferred() {
          let traced: StaticTraceGeometry = writer.put_densities(
            StaticTraceGeometry {
              layout: StaticLayout::Baked,
              first_index: base.index_start + section.draw.start,
              index_count: section.draw.count,
              vertex_start: base.vertex_start,
              vertex_count: description.geometry.vertex_count,
              surface,
              is_cut_out: class == StaticClass::CutOut,
              is_foliage: false,
              first_density: 0,
            },
            staged.get_section_densities(index),
          );

          writer.trace_geometries.push(traced);
        }
      }
    }

    sections
  }

  /// Appends a slot for each of an instanced group's `bands`, given as index ranges, drawn as `draw`. Returns the slots
  /// with their clusters and the bands' bounding sphere in mesh space.
  pub(super) fn put_bands(
    writer: &mut StaticSceneWriter<'_>,
    base: &StaticGeometryBase,
    clusters: &GeometryClusters<'_>,
    bands: &[VisualDrawRange],
    draw: StaticSlotDraw,
    info: StaticSlotInfo,
  ) -> StaticBandSlots {
    let slots: Vec<StaticWrittenSlot> = bands
      .iter()
      .map(|band| writer.put_slot(base, clusters.cut(band.start, band.count), draw, info))
      .collect();
    let clustered: usize = slots.iter().map(|it| it.clusters.count as usize).sum();
    let sphere: Vec4 = Self::bound_spheres(&writer.spheres[writer.spheres.len() - clustered..]);

    StaticBandSlots { slots, sphere }
  }

  /// Returns a level's surface for `resolve_surface`: its shader table entry with that entry's descriptor.
  pub(super) fn level_surface<'a>(
    surface: &'a SectorSurface,
    descriptors: &'a [XraySurfaceDescriptor],
  ) -> StaticSurfaceAsk<'a> {
    StaticSurfaceAsk {
      key: StaticSurfaceKey::Level(surface.shader_id),
      surface,
      descriptor: descriptors.get(surface.shader_id as usize),
    }
  }

  /// Returns a sphere around every sphere, centred on their box.
  fn bound_spheres(spheres: &[Vec4]) -> Vec4 {
    let (low, high): (Vec3, Vec3) = spheres.iter().fold((Vec3::MAX, Vec3::MIN), |(low, high), sphere| {
      (
        low.min(sphere.truncate() - sphere.w),
        high.max(sphere.truncate() + sphere.w),
      )
    });
    let center: Vec3 = (low + high) * 0.5;
    let radius: f32 = spheres
      .iter()
      .map(|sphere| sphere.truncate().distance(center) + sphere.w)
      .fold(0.0, f32::max);

    if spheres.is_empty() {
      Vec4::new(0.0, 0.0, 0.0, -1.0)
    } else {
      center.extend(radius)
    }
  }
}
