use xrf_math::glam::Vec4;
use xrf_renderer_contract::{StaticLayout, StaticMeshCluster};

use crate::scene::static_scene::draw::slot::static_row::StaticRow;
use crate::scene::static_scene::draw::slot::static_slot::StaticSlot;
use crate::scene::static_scene::draw::slot::static_slot_draw::StaticSlotDraw;
use crate::scene::static_scene::draw::slot::static_slot_info::StaticSlotInfo;
use crate::scene::static_scene::draw::slot::static_written_slot::StaticWrittenSlot;
use crate::scene::static_scene::draw::static_batch::StaticBatch;
use crate::scene::static_scene::draw::static_sight_sphere::StaticSightSphere;
use crate::scene::static_scene::geometry::static_cluster::StaticCluster;
use crate::scene::static_scene::geometry::static_cluster_run::StaticClusterRun;
use crate::scene::static_scene::geometry::static_geometry_base::StaticGeometryBase;
use crate::scene::static_scene::geometry::static_geometry_run::StaticGeometryRun;
use crate::scene::static_scene::geometry::static_geometry_source::StaticGeometrySource;
use crate::scene::static_scene::geometry::static_impostor::StaticImpostor;
use crate::scene::static_scene::geometry::static_impostor_corner::StaticImpostorCorner;
use crate::scene::static_scene::geometry::static_record_kind::StaticRecordKind;
use crate::scene::static_scene::geometry::static_record_run::StaticRecordRun;
use crate::scene::static_scene::geometry::static_spans::StaticSpans;
use crate::scene::static_scene::item::static_place::StaticPlace;
use crate::scene::static_scene::item::static_sorted_run::StaticSortedRun;
use crate::scene::static_scene::surface::static_surface::StaticSurface;
use crate::scene::static_scene::trace::static_trace_geometry::StaticTraceGeometry;
use crate::scene::static_scene::trace::static_trace_group::StaticTraceGroup;

/// Records of one scene item, gathered before its ranges are allocated, so each buffer gets one range an item.
///
/// Records refer to each other by index in the writer until `relocate` moves them to the allocated ranges. Geometry is
/// borrowed, not copied.
#[derive(Default)]
pub(crate) struct StaticSceneWriter<'a> {
  /// Vertices in each layout and indices, totalled over `geometry`.
  pub vertex_counts: [u32; StaticLayout::COUNT],
  pub index_count: u32,
  pub geometry: Vec<StaticGeometryRun<'a>>,
  pub clusters: Vec<StaticCluster>,
  /// Layout of each cluster, in whose words its vertices are counted.
  cluster_layouts: Vec<StaticLayout>,
  pub spheres: Vec<Vec4>,
  pub slots: Vec<StaticSlot>,
  pub places: Vec<StaticPlace>,
  pub rows: Vec<StaticRow>,
  /// Surfaces first requested by this item; other items share them once added.
  pub surfaces: Vec<StaticSurface>,
  pub impostors: Vec<StaticImpostor>,
  /// Corners of each impostor.
  pub corners: Vec<[StaticImpostorCorner; StaticImpostor::CORNERS]>,
  /// Two words of bone links for each vertex of a skinned model.
  pub skins: Vec<[u32; 2]>,
  pub slot_infos: Vec<StaticSlotInfo>,
  pub cluster_slots: Vec<u32>,
  pub impostor_shaders: Vec<u16>,
  /// Deferred sections and instanced meshes for ray tracing, and density words of their cut-out triangles.
  pub trace_geometries: Vec<StaticTraceGeometry>,
  pub trace_groups: Vec<StaticTraceGroup>,
  pub trace_densities: Vec<u32>,
  /// Strictly sorted translucent runs, which a view draws back to front.
  pub sorted_runs: Vec<StaticSortedRun>,
  /// World bounding spheres of its section clusters and own-pass meshes, with the parts each brings into sight.
  pub sights: Vec<StaticSightSphere>,
  pub capacities: [u32; StaticBatch::LIST_COUNT],
}

impl<'a> StaticSceneWriter<'a> {
  /// Appends a geometry to its layout and to the item's indices; `source` is read when the item is written.
  pub(crate) fn put_geometry(&mut self, layout: StaticLayout, source: StaticGeometrySource<'a>) -> StaticGeometryBase {
    let base: StaticGeometryBase = StaticGeometryBase {
      vertex_start: self.vertex_counts[layout.get_index()],
      index_start: self.index_count,
    };

    self.vertex_counts[layout.get_index()] += source.count_vertices();
    self.index_count += source.count_indices();
    self.geometry.push(StaticGeometryRun { layout, base, source });

    base
  }

  /// Appends the density words of a cut-out geometry's triangles (`StaticTraceDensity::measure`) and points
  /// `first_density` at them. Any other geometry gets zero and no words.
  pub(crate) fn put_densities(&mut self, mut geometry: StaticTraceGeometry, densities: &[u32]) -> StaticTraceGeometry {
    geometry.first_density = 0;

    if geometry.is_cut_out {
      geometry.first_density = self.trace_densities.len() as u32;
      self.trace_densities.extend_from_slice(densities);
    }

    geometry
  }

  /// Appends the clusters of one index range as a slot, and returns its index and run of clusters.
  pub(crate) fn put_slot(
    &mut self,
    base: &StaticGeometryBase,
    clusters: Vec<StaticMeshCluster>,
    StaticSlotDraw {
      kind,
      batch,
      surface,
      passes,
    }: StaticSlotDraw,
    info: StaticSlotInfo,
  ) -> StaticWrittenSlot {
    let slot: u32 = self.slots.len() as u32;
    let first_cluster: u32 = self.clusters.len() as u32;

    for StaticMeshCluster {
      first_index,
      triangles,
      sphere,
    } in clusters
    {
      self.clusters.push(StaticCluster {
        first_index: base.index_start + first_index,
        triangles,
        vertex_start: base.vertex_start,
        slot,
      });
      self.cluster_layouts.push(batch.layout);
      self.spheres.push(sphere);
      self.cluster_slots.push(slot);
    }

    let count: u32 = self.clusters.len() as u32 - first_cluster;

    self.slots.push(StaticSlot {
      first_cluster,
      cluster_count: count,
      place: 0,
      kind,
      batch: batch.get_index(),
      surface,
      passes,
      vertex_layout: batch.layout.get_index() as u32,
    });
    self.slot_infos.push(info);

    StaticWrittenSlot {
      slot,
      clusters: StaticClusterRun {
        first: first_cluster,
        count,
      },
    }
  }

  /// Lists its records by kind, leaving out the kinds it has none of.
  pub(crate) fn list_records(&self) -> impl Iterator<Item = StaticRecordRun<'_>> {
    let records: [StaticRecordRun<'_>; 8] = [
      StaticRecordRun::new(StaticRecordKind::Cluster, &self.clusters),
      StaticRecordRun::new(StaticRecordKind::ClusterSphere, &self.spheres),
      StaticRecordRun::new(StaticRecordKind::Slot, &self.slots),
      StaticRecordRun::new(StaticRecordKind::Place, &self.places),
      StaticRecordRun::new(StaticRecordKind::Impostor, &self.impostors),
      StaticRecordRun::new(StaticRecordKind::ImpostorCorner, &self.corners),
      StaticRecordRun::new(StaticRecordKind::Skin, &self.skins),
      StaticRecordRun::new(StaticRecordKind::TraceDensity, &self.trace_densities),
    ];

    records.into_iter().filter(|run| !run.records.bytes.is_empty())
  }

  /// Replaces the surface numbers of a sector's records by their `rows` in the scene's surfaces.
  pub(crate) fn relocate_surfaces(&mut self, rows: &[u32]) {
    let traced = self
      .trace_geometries
      .iter_mut()
      .chain(self.trace_groups.iter_mut().map(|group| &mut group.geometry))
      .map(|geometry| &mut geometry.surface);

    for surface in self
      .slots
      .iter_mut()
      .map(|slot| &mut slot.surface)
      .chain(self.impostors.iter_mut().map(|impostor| &mut impostor.surface))
      .chain(traced)
    {
      *surface = rows[*surface as usize];
    }
  }

  /// Moves the records' references to the item's allocated ranges; the CPU's cluster slots stay relative.
  pub(crate) fn relocate(&mut self, spans: &StaticSpans) {
    let words: [u32; StaticLayout::COUNT] =
      std::array::from_fn(|layout| StaticSpans::get_offset(spans.words[layout].as_ref()));
    let indices: u32 = StaticSpans::get_offset(spans.indices.as_ref());
    let clusters: u32 = StaticSpans::get_offset(spans.clusters.as_ref());
    let slots: u32 = StaticSpans::get_offset(spans.slots.as_ref());
    let places: u32 = StaticSpans::get_offset(spans.places.as_ref());
    let impostors: u32 = StaticSpans::get_offset(spans.impostors.as_ref());
    let densities: u32 = StaticSpans::get_offset(spans.trace_densities.as_ref());

    for (cluster, layout) in self.clusters.iter_mut().zip(&self.cluster_layouts) {
      cluster.first_index += indices;
      cluster.vertex_start += words[layout.get_index()];
      cluster.slot += slots;
    }

    for slot in &mut self.slots {
      slot.first_cluster += clusters;
    }

    // Index of an instance's impostor in its place, or -1 for none.
    for place in &mut self.places {
      if place.info.z >= 0.0 {
        place.info.z = (place.info.z as u32 + impostors) as f32;
      }
    }

    for row in &mut self.rows {
      row.place += places;
      row.slot += slots;

      if row.lod != StaticRow::NO_LOD {
        row.lod += impostors;
      }
    }

    for info in &mut self.slot_infos {
      info.first_place += places;
    }

    for geometry in self
      .trace_geometries
      .iter_mut()
      .chain(self.trace_groups.iter_mut().map(|group| &mut group.geometry))
    {
      geometry.first_index += indices;
      geometry.vertex_start += words[geometry.layout.get_index()];

      if geometry.is_cut_out {
        geometry.first_density += densities;
      }
    }

    for group in &mut self.trace_groups {
      group.first_place += places;
    }

    for run in &mut self.sorted_runs {
      run.clusters.first += clusters;
      run.place = run.place.map(|place| place + places);
    }
  }
}
