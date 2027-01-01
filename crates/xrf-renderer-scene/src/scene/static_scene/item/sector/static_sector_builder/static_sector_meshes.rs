use xrf_math::glam::{Mat4, Vec2, Vec4};
use xrf_renderer_contract::{StaticMeshRange, StaticSector, StaticSectorMesh, StaticVertex, VertexLayout};

use crate::scene::static_scene::draw::slot::static_row::StaticRow;
use crate::scene::static_scene::draw::slot::static_slot::StaticSlot;
use crate::scene::static_scene::draw::slot::static_slot_draw::StaticSlotDraw;
use crate::scene::static_scene::draw::slot::static_slot_info::StaticSlotInfo;
use crate::scene::static_scene::draw::slot::static_written_slot::StaticWrittenSlot;
use crate::scene::static_scene::draw::static_batch::StaticBatch;
use crate::scene::static_scene::draw::static_class::StaticClass;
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
  /// Appends the sector's mesh at `index`: its geometry once from `source`, a slot a band, its places, and a row a
  /// place and band.
  pub(super) fn put_mesh(&mut self, index: u32, source: StaticGeometrySource<'static>) {
    let sector: &StaticSector = self.sector;
    let mesh: &StaticSectorMesh = &sector.meshes[index as usize];
    let Some(finest) = mesh.bands.first().filter(|_| !mesh.geometry.indices.is_empty()) else {
      return;
    };

    if mesh.places.is_empty() {
      return;
    }

    let Some(
      dressed @ StaticSurfaceUse {
        surface, class, passes, ..
      },
    ) = self.use_surface(&mesh.surface)
    else {
      return;
    };
    let batch: StaticBatch = dressed.get_batch(mesh.layout);
    let base: StaticGeometryBase = self.writer.put_geometry(mesh.layout, source);
    let first_place: u32 = self.writer.places.len() as u32;
    let StaticBandSlots { slots, sphere }: StaticBandSlots = self.put_bands(
      &base,
      &mesh.bands,
      StaticSlotDraw {
        kind: StaticSlot::LISTED,
        batch,
        surface,
        passes,
      },
      StaticSlotInfo {
        sector: sector.sector,
        shader_id: mesh.surface.material,
        mesh: Some(index),
        first_place,
      },
    );
    // Traced at full detail without sway; a few centimetres of sway or a coarser band do not show in a reflection.
    let mut traced: Option<StaticTraceGroup> = class.is_deferred().then(|| StaticTraceGroup {
      geometry: self.put_densities(
        StaticTraceGeometry {
          layout: mesh.layout,
          first_index: base.index_start + finest.indices.start,
          index_count: finest.indices.len() as u32,
          vertex_start: base.vertex_start,
          vertex_count: mesh.geometry.get_vertex_count(),
          surface,
          is_cut_out: class == StaticClass::CutOut,
          is_swaying: batch.is_swaying,
          first_density: 0,
        },
        &mesh.geometry,
        finest.indices.start,
      ),
      first_place,
      transforms: Vec::with_capacity(mesh.places.len()),
    });
    let uv_density: Option<Vec2> = StaticUvDensity::measure(
      mesh.layout,
      &mesh.geometry,
      finest.indices.start,
      finest.indices.len() as u32,
    );
    let impostors: u32 = self.writer.impostors.len() as u32;
    let instanced: StaticInstancedMesh = StaticInstancedMesh {
      batch,
      passes,
      slots,
      windows: mesh.detail_steps.max(1),
      sphere,
      sway_reach: Self::measure_sway_reach(mesh),
    };

    for place in &mesh.places {
      let transform: &Mat4 = &place.transform;
      let lod: u32 = place
        .impostor
        .filter(|impostor| *impostor < impostors)
        .unwrap_or(StaticRow::NO_LOD);

      instanced.put_place(&mut self.writer, &mut self.swaying, place, lod);

      if let Some(uv_density) = uv_density {
        let scale: f32 = StaticScene::get_scale(transform);

        self.streaming_bounds.push(TextureStreamingBounds {
          sphere: transform.transform_point3(sphere.truncate()).extend(sphere.w * scale),
          uv_density: uv_density / scale,
          surface,
        });
      }

      if let Some(traced) = &mut traced {
        traced.transforms.push(StaticTraceGroup::pack_transform(transform));
      }
    }

    self.writer.trace_groups.extend(traced);
  }

  /// Appends a slot for each of a mesh's `bands`, drawn as `draw`. Returns the slots with their clusters and the bands'
  /// bounding sphere in mesh space.
  fn put_bands(
    &mut self,
    base: &StaticGeometryBase,
    bands: &[StaticMeshRange],
    draw: StaticSlotDraw,
    info: StaticSlotInfo,
  ) -> StaticBandSlots {
    let slots: Vec<StaticWrittenSlot> = bands
      .iter()
      .map(|band| self.writer.put_slot(base, &band.clusters, draw, info))
      .collect();
    let spheres: Vec<Vec4> = bands
      .iter()
      .flat_map(|band| &band.clusters)
      .map(|cluster| cluster.sphere)
      .collect();

    StaticBandSlots {
      slots,
      sphere: Self::bound_spheres(&spheres),
    }
  }

  /// Returns the greatest distance of a tree's vertices from its foot, each weighted by its rigidity; zero for a mesh
  /// that does not sway.
  ///
  /// Multiplied by the wind's amplitude, it gives the farthest lean of any vertex before the place's scale.
  fn measure_sway_reach(mesh: &StaticSectorMesh) -> f32 {
    if mesh.layout != VertexLayout::Tree {
      return 0.0;
    }

    mesh
      .geometry
      .words
      .as_chunks::<{ VertexLayout::STRIDE as usize }>()
      .0
      .iter()
      .map(|vertex| {
        let rigidity: f32 = f32::from((vertex[VertexLayout::EXTRA] as u16).cast_signed()) / 2048.0;

        StaticVertex::get_position(vertex).length() * rigidity.abs()
      })
      .filter(|reach| reach.is_finite())
      .fold(0.0, f32::max)
  }
}
