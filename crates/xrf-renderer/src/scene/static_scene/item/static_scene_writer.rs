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
use crate::scene::static_scene::geometry::static_spans::StaticSpans;
use crate::scene::static_scene::item::static_place::StaticPlace;
use crate::scene::static_scene::item::static_sorted_run::StaticSortedRun;
use crate::scene::static_scene::surface::static_surface::StaticSurface;
use crate::scene::static_scene::trace::static_trace_geometry::StaticTraceGeometry;
use crate::scene::static_scene::trace::static_trace_group::StaticTraceGroup;

/// What one scene item adds, gathered before its ranges are taken: its records name each other by their indices in
/// here, and `relocate` moves them to where its ranges put them, so each buffer gets one range an item. Its geometry is
/// borrowed where it lies, never copied in here.
#[derive(Default)]
pub(crate) struct StaticSceneWriter<'a> {
  /// Its vertices in each layout and its indices, counted over `geometry`.
  pub vertex_counts: [u32; StaticLayout::COUNT],
  pub index_count: u32,
  pub geometry: Vec<StaticGeometryRun<'a>>,
  pub clusters: Vec<StaticCluster>,
  /// Each cluster's layout, whose words its vertices are counted in.
  cluster_layouts: Vec<StaticLayout>,
  pub spheres: Vec<Vec4>,
  pub slots: Vec<StaticSlot>,
  pub places: Vec<StaticPlace>,
  pub rows: Vec<StaticRow>,
  /// Surfaces first asked for by this item, which every item shares once they are in.
  pub surfaces: Vec<StaticSurface>,
  pub impostors: Vec<StaticImpostor>,
  /// `StaticGeometry::CORNER_VECTORS` an impostor.
  pub corners: Vec<Vec4>,
  /// Two words a vertex of a skinned model.
  pub skins: Vec<u32>,
  pub slot_infos: Vec<StaticSlotInfo>,
  pub cluster_slots: Vec<u32>,
  pub impostor_shaders: Vec<u16>,
  /// Its deferred sections and instanced meshes for the acceleration structures, and its cut-out triangles' density
  /// words.
  pub trace_geometries: Vec<StaticTraceGeometry>,
  pub trace_groups: Vec<StaticTraceGroup>,
  pub trace_densities: Vec<u32>,
  /// Its strictly sorted translucent runs, which a view draws back to front.
  pub sorted_runs: Vec<StaticSortedRun>,
  /// World bounding spheres of its section clusters and own-pass meshes, with what each brings into sight.
  pub sights: Vec<StaticSightSphere>,
  pub capacities: [u32; StaticBatch::LIST_COUNT],
}

impl<'a> StaticSceneWriter<'a> {
  /// Puts a geometry after those of its layout and the item's indices, read from `source` when the item is written.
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

  /// Appends a cut-out geometry's triangle density words, `densities` as `StaticTraceDensity::measure` gives them for
  /// the triangles it draws, and points `first_density` at them; zero otherwise.
  pub(crate) fn put_densities(&mut self, mut geometry: StaticTraceGeometry, densities: &[u32]) -> StaticTraceGeometry {
    geometry.first_density = 0;

    if geometry.is_cut_out {
      geometry.first_density = self.trace_densities.len() as u32;
      self.trace_densities.extend_from_slice(densities);
    }

    geometry
  }

  /// Puts the clusters covering one index range as one slot; answers its index and the run of clusters it took.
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

  /// Moves every record's references from indices in here to where the item's ranges put them; the CPU's cluster slots
  /// stay counted from the item's own first.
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

    // An instance's impostor, as its place names it for the draw: -1 for none.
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
