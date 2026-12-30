use xrf_collections::HashMap;
use xrf_material::XraySurfaceDescriptor;
use xrf_math::glam::{Vec3, Vec4};
use xrf_math::{Aabb, Vector3d};
use xrf_renderer_contract::{StaticGeometryWords, StaticSector};
use xrf_visual::{SectorDescription, SectorSection, SectorSurface};

use crate::scene::static_scene::geometry::static_geometry_source::StaticGeometrySource;
use crate::scene::static_scene::item::sector::static_sector_records::StaticSectorRecords;
use crate::scene::static_scene::item::sector::static_sector_surface::StaticSectorSurface;
use crate::scene::static_scene::item::static_scene_writer::StaticSceneWriter;
use crate::scene::static_scene::item::static_swaying_place::StaticSwayingPlace;
use crate::scene::static_scene::surface::static_surface_use::StaticSurfaceUse;
use crate::scene::static_scene::trace::static_trace_density::StaticTraceDensity;
use crate::scene::static_scene::trace::static_trace_geometry::StaticTraceGeometry;
use crate::scene::texture::streaming::texture_streaming_bounds::TextureStreamingBounds;

mod static_band_slots;
mod static_instanced_mesh;
mod static_sector_impostors;
mod static_sector_instances;
mod static_sector_sections;

/// Builder of a sector's records from its package: its baked sections as single draws, its tree groups as rows and its
/// impostors.
///
/// It needs neither the scene nor the GPU, so it runs on a loader thread.
pub(crate) struct StaticSectorBuilder<'a> {
  sector: &'a StaticSector,
  /// Level's shader table.
  descriptors: &'a [XraySurfaceDescriptor],
  writer: StaticSceneWriter<'static>,
  surfaces: Vec<StaticSectorSurface>,
  /// Use of each shader table entry met so far; `None` for one that is never drawn.
  uses: HashMap<u16, Option<StaticSurfaceUse>>,
  swaying: Vec<StaticSwayingPlace>,
  streaming_bounds: Vec<TextureStreamingBounds>,
  /// World sphere of each baked section.
  sections: Vec<Vec4>,
}

impl<'a> StaticSectorBuilder<'a> {
  /// Builds the records of `sector`, whose staged geometry is `baked` and, in package order, `instances`.
  pub(crate) fn build(
    sector: &'a StaticSector,
    descriptors: &'a [XraySurfaceDescriptor],
    baked: StaticGeometrySource<'static>,
    instances: Vec<StaticGeometrySource<'static>>,
  ) -> StaticSectorRecords {
    let mut builder: Self = Self {
      sector,
      descriptors,
      writer: StaticSceneWriter::default(),
      surfaces: Vec::new(),
      uses: HashMap::new(),
      swaying: Vec::new(),
      streaming_bounds: Vec::new(),
      sections: Vec::new(),
    };
    let description: &SectorDescription = &sector.package.description;

    builder.put_sections(baked);

    if let Some(impostors) = &description.impostors {
      builder.put_impostors(impostors);
    }

    for (mesh, geometry) in instances.into_iter().enumerate() {
      builder.put_instances(mesh as u32, geometry);
    }

    let standing: Vec<Vec4> = builder
      .writer
      .rows
      .iter()
      .map(|row| row.sphere)
      .chain(builder.writer.impostors.iter().map(|impostor| impostor.sphere))
      .filter(|it| it.w >= 0.0)
      .collect();
    let bounds: Option<Aabb> = Self::bound_sector(&description.sections, &standing);
    let spheres: Vec<Vec4> = builder
      .sections
      .into_iter()
      .filter(|it| it.w >= 0.0)
      .chain(standing)
      .collect();

    StaticSectorRecords {
      sector: description.sector,
      writer: builder.writer,
      surfaces: builder.surfaces,
      swaying: builder.swaying,
      streaming_bounds: builder.streaming_bounds,
      bounds,
      sphere: Self::bound_spheres(&spheres),
    }
  }

  /// Returns the use of a shader table entry's surface, adding it to the sector's on the first request; `None` for a
  /// surface that is never drawn.
  fn use_surface(&mut self, surface: &SectorSurface) -> Option<StaticSurfaceUse> {
    if let Some(known) = self.uses.get(&surface.shader_id) {
      return *known;
    }

    let descriptor: Option<&XraySurfaceDescriptor> = self.descriptors.get(surface.shader_id as usize);
    let planned: Option<StaticSurfaceUse> = StaticSurfaceUse::plan(self.surfaces.len() as u32 + 1, surface, descriptor);

    if planned.is_some() {
      self.put_surface(surface, false);
    }

    self.uses.insert(surface.shader_id, planned);

    planned
  }

  /// Adds a surface to the sector's and returns its number, counted from one.
  fn put_surface(&mut self, surface: &SectorSurface, is_impostor: bool) -> u32 {
    self.surfaces.push(StaticSectorSurface {
      surface: surface.clone(),
      is_impostor,
    });

    self.surfaces.len() as u32
  }

  /// Adds the density words of a cut-out `traced` geometry, whose triangles are `words`' indices from `start` on, and
  /// returns it pointing at them; one past the indices gets none, and any other geometry is returned as it is.
  fn put_densities(
    &mut self,
    traced: StaticTraceGeometry,
    words: &StaticGeometryWords,
    start: u32,
  ) -> StaticTraceGeometry {
    if !traced.is_cut_out {
      return traced;
    }

    let densities: Vec<u32> = words
      .indices
      .get(start as usize..start as usize + traced.index_count as usize)
      .map_or_else(Vec::new, |indices| {
        StaticTraceDensity::measure(traced.layout, &words.words, indices)
      });

    self.writer.put_densities(traced, &densities)
  }

  /// Returns a box around a sector's baked `sections`, each by its own extent, and the spheres in `standing`, `None`
  /// for neither.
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
