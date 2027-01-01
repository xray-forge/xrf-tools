use xrf_error::{XrfError, XrfResult};
use xrf_math::glam::Vec4;
use xrf_renderer_contract::{RenderPoolUse, RenderStaticReport, StaticMeshCluster, StaticSectorSize, VertexLayout};
use xrf_renderer_core::{
  FrameEncoder, ProxyHandle, ProxyStore, Span, SpanBuffer, SpanGrowthPlan, SpanLane, StagedLane, StoreMirror,
};

use crate::context::gpu_requirements::can_trace;
use crate::scene::static_scene::draw::slot::static_row::StaticRow;
use crate::scene::static_scene::draw::slot::static_slot::StaticSlot;
use crate::scene::static_scene::geometry::static_arena::StaticArena;
use crate::scene::static_scene::geometry::static_arena_growth::StaticArenaGrowth;
use crate::scene::static_scene::geometry::static_arena_growth_plan::StaticArenaGrowthPlan;
use crate::scene::static_scene::geometry::static_cluster::StaticCluster;
use crate::scene::static_scene::geometry::static_geometry_run::StaticGeometryRun;
use crate::scene::static_scene::geometry::static_geometry_source::StaticGeometrySource;
use crate::scene::static_scene::geometry::static_impostor::StaticImpostor;
use crate::scene::static_scene::geometry::static_impostor_corner::StaticImpostorCorner;
use crate::scene::static_scene::geometry::static_record_kind::StaticRecordKind;
use crate::scene::static_scene::geometry::static_record_run::StaticRecordRun;
use crate::scene::static_scene::geometry::static_spans::StaticSpans;
use crate::scene::static_scene::item::sector::static_staged_records::StaticStagedRecords;
use crate::scene::static_scene::item::sector::static_staged_run::StaticStagedRun;
use crate::scene::static_scene::item::static_place::StaticPlace;
use crate::scene::static_scene::item::static_scene_writer::StaticSceneWriter;

/// A static scene's geometry on the GPU: span buffers each item takes a range of, and the dense rows the cull walks.
///
/// A cull walks the clusters and impostors whole, so a freed range is cleared to read as nothing.
pub(crate) struct StaticGeometry {
  /// Vertices of each layout, also read by acceleration structure builds where rays are traced.
  pub words: [SpanBuffer; VertexLayout::COUNT],
  pub indices: SpanBuffer,
  /// Clusters, with their spheres in the `CLUSTER_SPHERES` lane.
  pub clusters: SpanBuffer,
  pub slots: SpanBuffer,
  pub places: SpanBuffer,
  /// Rows of every place, dense for the row cull.
  pub rows: StoreMirror,
  /// Impostors, with lanes for their corners, their draw terms from this frame's cull, and the list of those drawn this
  /// frame.
  ///
  /// A corner is two vectors: position and hemisphere term, then atlas coordinate and sun term.
  pub impostors: SpanBuffer,
  /// Links of skinned models, two words a vertex, and bone matrices of objects, three rows a bone.
  pub skins: SpanBuffer,
  pub bones: SpanBuffer,
  /// One density word per cut-out traced triangle, for the ray's hole test (`StaticTraceDensity`).
  pub trace_densities: SpanBuffer,
  row_records: ProxyStore<StaticRow>,
  /// Place zero, where every single draw stands, since its geometry is already in renderer space. Never freed.
  origin: Span,
  /// Whether the device traces rays, so the vertices and indices are also acceleration structure input.
  is_traced: bool,
}

impl StaticGeometry {
  /// Most triangles in a cluster.
  pub(crate) const CLUSTER_TRIANGLES: u32 = StaticMeshCluster::MAX_TRIANGLES;

  /// Vertices pulled by one cluster's draw; the tail of a short cluster is collapsed.
  pub(crate) const CLUSTER_VERTICES: u32 = Self::CLUSTER_TRIANGLES * 3;

  /// Lane of the clusters' spheres.
  pub(crate) const CLUSTER_SPHERES: usize = 1;

  /// Lanes of the impostors: corners, this frame's terms, and the list of those drawn.
  pub(crate) const IMPOSTOR_CORNERS: usize = 1;
  pub(crate) const IMPOSTOR_TERMS: usize = 2;
  pub(crate) const IMPOSTOR_LIST: usize = 3;

  pub(crate) fn new(device: &wgpu::Device) -> Self {
    let storage: wgpu::BufferUsages = wgpu::BufferUsages::STORAGE;
    let words: u64 = u64::from(VertexLayout::STRIDE) * 4;
    let is_traced: bool = can_trace(device);
    let traced: wgpu::BufferUsages = if is_traced {
      storage | wgpu::BufferUsages::BLAS_INPUT
    } else {
      storage
    };
    let mut places: SpanBuffer = SpanBuffer::new(
      device,
      "static places",
      size_of::<StaticPlace>() as u64,
      storage,
      1 << 10,
    );
    let origin: Span = places
      .try_allocate(1)
      .expect("A fresh span buffer holds its first element");

    assert_eq!(origin.get_offset(), 0, "The origin place is the first");
    places.write(&origin, 0, bytemuck::bytes_of(&StaticPlace::default()));

    Self {
      words: [
        SpanBuffer::new(device, "static baked vertices", words, traced, 1 << 14),
        SpanBuffer::new(device, "static tree vertices", words, traced, 1 << 14),
        SpanBuffer::new(device, "static model vertices", words, traced, 1 << 14),
      ],
      indices: SpanBuffer::new(device, "static indices", 4, traced, 1 << 16),
      clusters: SpanBuffer::with_lanes(
        device,
        &[
          SpanLane::new("static clusters", size_of::<StaticCluster>() as u64),
          SpanLane::new("static spheres", size_of::<Vec4>() as u64),
        ],
        storage,
        1 << 12,
      ),
      slots: SpanBuffer::new(device, "static slots", size_of::<StaticSlot>() as u64, storage, 1 << 10),
      places,
      rows: StoreMirror::new(device, "static rows", size_of::<StaticRow>() as u64, storage),
      impostors: SpanBuffer::with_lanes(
        device,
        &[
          SpanLane::new("static impostors", size_of::<StaticImpostor>() as u64),
          SpanLane::new(
            "static impostor corners",
            size_of::<[StaticImpostorCorner; StaticImpostor::CORNERS]>() as u64,
          ),
          SpanLane::new("static impostor terms", 16),
          SpanLane::new("static impostor list", 4),
        ],
        storage,
        1 << 8,
      ),
      skins: SpanBuffer::new(device, "static model skins", 8, storage, 1 << 14),
      bones: SpanBuffer::new(device, "static bones", size_of::<Vec4>() as u64, storage, 1 << 12),
      trace_densities: SpanBuffer::new(device, "static trace densities", 4, storage, 1 << 14),
      row_records: ProxyStore::new(),
      origin,
      is_traced,
    }
  }

  /// Returns the use of its pools for the static report.
  pub(crate) fn get_pools(&self) -> RenderStaticReport {
    RenderStaticReport {
      slots: Self::report_use(&self.slots),
      places: Self::report_use(&self.places),
      rows: RenderPoolUse {
        used: self.row_records.len() as u32,
        capacity: self.rows.get_capacity(),
      },
      lods: Self::report_use(&self.impostors),
      clusters: Self::report_use(&self.clusters),
      ..Default::default()
    }
  }

  /// Returns the clusters the cull walks: the whole buffer, where a free range reads as empty clusters.
  pub(crate) fn get_cluster_count(&self) -> u32 {
    self.clusters.get_capacity()
  }

  /// Returns the rows the cull walks, as of the last `flush`.
  pub(crate) fn get_row_count(&self) -> u32 {
    self.rows.get_count()
  }

  /// Returns the impostors the cull walks: the whole buffer, where a free range reads as no impostor.
  pub(crate) fn get_impostor_count(&self) -> u32 {
    self.impostors.get_capacity()
  }

  /// Returns place zero, where every single draw stands.
  pub(crate) fn get_origin(&self) -> u32 {
    self.origin.get_offset()
  }

  /// Returns whether the device traces rays, so the vertices and indices are also acceleration structure input.
  pub(crate) fn is_traced(&self) -> bool {
    self.is_traced
  }

  /// Uploads what was added, changed and removed since the last frame.
  pub(crate) fn flush(&mut self, device: &wgpu::Device, encoder: &mut FrameEncoder) {
    xrf_profiler::scope!("flush geometry");

    for buffer in self.list_spans_mut() {
      buffer.flush(encoder);
    }

    self.rows.sync(device, encoder, &mut self.row_records, |row| *row);
  }

  /// Adds a row, a place with a progressive band, to the rows the cull walks.
  pub(crate) fn add_row(&mut self, row: StaticRow) -> ProxyHandle<StaticRow> {
    self.row_records.add(row)
  }

  /// Returns a row for changing; it is uploaded again on the next `flush`.
  pub(crate) fn get_row_mut(&mut self, row: ProxyHandle<StaticRow>) -> Option<&mut StaticRow> {
    self.row_records.get_mut(row)
  }

  /// Returns the growths that fit the sectors in `size` on top of the vertex and index arenas' content, so loading does
  /// not double and copy them repeatedly.
  ///
  /// # Errors
  ///
  /// Returns an error when an arena would outgrow the device's `limits`, or the size does not fit one.
  pub(crate) fn plan_reserve(
    &self,
    limits: &wgpu::Limits,
    size: &StaticSectorSize,
  ) -> XrfResult<Vec<StaticArenaGrowthPlan>> {
    let mut plans: Vec<StaticArenaGrowthPlan> = Vec::new();

    for (arena, count) in [
      (StaticArena::Vertices(VertexLayout::Baked), size.baked_vertices),
      (StaticArena::Vertices(VertexLayout::Tree), size.mesh_vertices),
      (StaticArena::Indices, size.indices),
    ] {
      let plan: Option<SpanGrowthPlan> = self.get_arena(arena).plan_reserve(limits, Self::fit_count(count)?)?;

      plans.extend(plan.map(|plan| StaticArenaGrowthPlan { arena, plan }));
    }

    Ok(plans)
  }

  /// Replaces an arena's buffers by larger ones a loader thread made, keeping its content.
  pub(crate) fn adopt(&mut self, encoder: &mut FrameEncoder, StaticArenaGrowth { arena, growth }: StaticArenaGrowth) {
    self.get_arena_mut(arena).adopt(encoder, growth);
  }

  fn get_arena(&self, arena: StaticArena) -> &SpanBuffer {
    match arena {
      StaticArena::Vertices(layout) => &self.words[layout.get_index()],
      StaticArena::Indices => &self.indices,
    }
  }

  fn get_arena_mut(&mut self, arena: StaticArena) -> &mut SpanBuffer {
    match arena {
      StaticArena::Vertices(layout) => &mut self.words[layout.get_index()],
      StaticArena::Indices => &mut self.indices,
    }
  }

  /// Converts a count to the arenas' `u32` element count, failing when it does not fit.
  fn fit_count(count: u64) -> XrfResult<u32> {
    u32::try_from(count)
      .map_err(|_| XrfError::invalid(format!("The level sizes {count} elements, past an arena's reach")))
  }

  /// Removes a row; the last row moves into its slot.
  pub(crate) fn remove_row(&mut self, row: ProxyHandle<StaticRow>) {
    self.row_records.remove(row);
  }

  /// Allocates a range of each buffer the writer has data for, and frees them all again on an error.
  pub(crate) fn allocate(
    &mut self,
    device: &wgpu::Device,
    encoder: &mut FrameEncoder,
    writer: &StaticSceneWriter<'_>,
  ) -> XrfResult<StaticSpans> {
    let mut spans: StaticSpans = StaticSpans::default();
    let counts: [usize; 7] = [
      writer.index_count as usize,
      writer.clusters.len(),
      writer.slots.len(),
      writer.places.len(),
      writer.impostors.len(),
      writer.skins.len(),
      writer.trace_densities.len(),
    ];
    let mut result: XrfResult<()> = Ok(());

    for (layout, count) in writer.vertex_counts.iter().enumerate() {
      if result.is_ok() {
        result = Self::allocate_span(&mut self.words[layout], device, encoder, *count as usize)
          .map(|span| spans.words[layout] = span);
      }
    }

    let buffers: [(&mut SpanBuffer, &mut Option<Span>); 7] = [
      (&mut self.indices, &mut spans.indices),
      (&mut self.clusters, &mut spans.clusters),
      (&mut self.slots, &mut spans.slots),
      (&mut self.places, &mut spans.places),
      (&mut self.impostors, &mut spans.impostors),
      (&mut self.skins, &mut spans.skins),
      (&mut self.trace_densities, &mut spans.trace_densities),
    ];

    for ((buffer, held), count) in buffers.into_iter().zip(counts) {
      if result.is_ok() {
        result = Self::allocate_span(buffer, device, encoder, count).map(|span| *held = span);
      }
    }

    match result {
      Ok(()) => Ok(spans),
      Err(error) => {
        self.release(spans);

        Err(error)
      }
    }
  }

  /// Queues a writer's geometry and records into its ranges; staged geometry is copied on the GPU.
  pub(crate) fn write(&mut self, spans: &StaticSpans, writer: &StaticSceneWriter<'_>) {
    self.write_geometry(spans, writer);

    for StaticRecordRun { kind, records } in writer.list_records() {
      if let Some(span) = kind.find_span(spans) {
        self
          .get_records_mut(kind)
          .write_lane(span, kind.get_lane(), 0, records.bytes);
      }
    }
  }

  /// Queues a writer's geometry into its ranges, and copies of its records from `staged`, where a loader thread wrote
  /// them.
  pub(crate) fn copy(&mut self, spans: &StaticSpans, writer: &StaticSceneWriter<'_>, staged: &StaticStagedRecords) {
    self.write_geometry(spans, writer);

    for StaticStagedRun { kind, records } in &staged.runs {
      if let Some(span) = kind.find_span(spans) {
        Self::copy_staged(self.get_records_mut(*kind), span, kind.get_lane(), 0, records);
      }
    }
  }

  fn write_geometry(&mut self, spans: &StaticSpans, writer: &StaticSceneWriter<'_>) {
    for StaticGeometryRun { layout, base, source } in &writer.geometry {
      if let (Some(words), Some(indices)) = (&spans.words[layout.get_index()], &spans.indices) {
        let vertices: &mut SpanBuffer = &mut self.words[layout.get_index()];

        match source {
          StaticGeometrySource::Host {
            words: vertex_words,
            indices: index_words,
          } => {
            vertices.write(words, base.vertex_start, bytemuck::cast_slice(vertex_words));
            self
              .indices
              .write(indices, base.index_start, bytemuck::cast_slice(index_words));
          }
          StaticGeometrySource::Staged {
            vertices: vertex_lane,
            indices: index_lane,
          } => {
            Self::copy_staged(vertices, words, 0, base.vertex_start, vertex_lane);
            Self::copy_staged(&mut self.indices, indices, 0, base.index_start, index_lane);
          }
        }
      }
    }
  }

  /// Queues copies of the `staged` elements into `lane` of a span of `buffer`, from the span's element `first`.
  fn copy_staged(buffer: &mut SpanBuffer, span: &Span, lane: usize, first: u32, staged: &StagedLane) {
    for piece in &staged.pieces {
      buffer.copy_lane(
        span,
        lane,
        first + piece.first,
        &piece.buffer,
        piece.offset,
        piece.count,
      );
    }
  }

  /// Returns the span buffer that holds the records of `kind`.
  fn get_records_mut(&mut self, kind: StaticRecordKind) -> &mut SpanBuffer {
    match kind {
      StaticRecordKind::Cluster | StaticRecordKind::ClusterSphere => &mut self.clusters,
      StaticRecordKind::Slot => &mut self.slots,
      StaticRecordKind::Place => &mut self.places,
      StaticRecordKind::Impostor | StaticRecordKind::ImpostorCorner => &mut self.impostors,
      StaticRecordKind::Skin => &mut self.skins,
      StaticRecordKind::TraceDensity => &mut self.trace_densities,
    }
  }

  /// Frees an item's ranges, clearing the clusters and impostors first, since the cull walks them whole.
  pub(crate) fn release(&mut self, spans: StaticSpans) {
    let StaticSpans {
      words,
      indices,
      clusters,
      slots,
      places,
      impostors,
      skins,
      trace_densities,
    } = spans;

    for (layout, span) in words.into_iter().enumerate() {
      if let Some(span) = span {
        self.words[layout].free(span);
      }
    }

    if let Some(span) = clusters {
      self.clusters.clear(&span);
      self.clusters.free(span);
    }

    if let Some(span) = impostors {
      self.impostors.clear(&span);
      self.impostors.free(span);
    }

    for (buffer, span) in [
      (&mut self.indices, indices),
      (&mut self.slots, slots),
      (&mut self.places, places),
      (&mut self.skins, skins),
      (&mut self.trace_densities, trace_densities),
    ] {
      if let Some(span) = span {
        buffer.free(span);
      }
    }
  }

  fn list_spans_mut(&mut self) -> [&mut SpanBuffer; 11] {
    let [baked, tree, model] = &mut self.words;

    [
      baked,
      tree,
      model,
      &mut self.indices,
      &mut self.clusters,
      &mut self.slots,
      &mut self.places,
      &mut self.impostors,
      &mut self.skins,
      &mut self.bones,
      &mut self.trace_densities,
    ]
  }

  /// Allocates `count` elements of a buffer, or returns `None` for zero.
  fn allocate_span(
    buffer: &mut SpanBuffer,
    device: &wgpu::Device,
    encoder: &mut FrameEncoder,
    count: usize,
  ) -> XrfResult<Option<Span>> {
    if count == 0 {
      return Ok(None);
    }

    buffer.allocate(device, encoder, count as u32).map(Some)
  }

  /// Reports a span buffer's elements in use and its capacity.
  fn report_use(buffer: &SpanBuffer) -> RenderPoolUse {
    RenderPoolUse {
      used: buffer.get_capacity() - buffer.get_free(),
      capacity: buffer.get_capacity(),
    }
  }
}
