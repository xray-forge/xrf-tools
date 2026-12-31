use xrf_error::XrfResult;
use xrf_material::XraySurfaceDescriptor;
use xrf_renderer_contract::{StaticGeometryWords, StaticSector, VertexLayout};
use xrf_renderer_core::{StagedLanes, StagingBuffer, StagingLane, UploadContext};

use crate::scene::static_scene::geometry::static_geometry_source::StaticGeometrySource;
use crate::scene::static_scene::item::sector::static_sector_builder::StaticSectorBuilder;
use crate::scene::static_scene::item::sector::static_sector_records::StaticSectorRecords;
use crate::scene::static_scene::item::static_scene_writer::StaticSceneWriter;
use crate::scene::static_scene::trace::static_trace::trace_structures::TraceStructures;

/// Sector prepared on a loader thread: its geometry in staging buffers, and its records, which move to their ranges
/// once the scene allocated them (`StaticPlacedSector`).
///
/// Its package is freed once staged.
pub(crate) struct StaticStagedSector {
  pub records: StaticSectorRecords,
  /// Staging buffers of its geometry.
  pub pages: Vec<StagingBuffer>,
  /// Acceleration structures of the sector, not built yet; `None` unless `create_structures` made them.
  pub structures: Option<TraceStructures>,
  /// Bytes of its package.
  pub bytes: u64,
}

impl StaticStagedSector {
  /// Writes `sector`'s geometry into staging buffers from `uploads` and builds its records, taking its surfaces from
  /// `descriptors`, the level's shader table.
  ///
  /// Safe on any thread, since it does not lock the queue.
  ///
  /// # Errors
  ///
  /// Returns an error when the device is out of memory or lost.
  pub(crate) fn stage(
    uploads: &UploadContext,
    sector: StaticSector,
    descriptors: &[XraySurfaceDescriptor],
  ) -> XrfResult<Self> {
    let geometries: Vec<&StaticGeometryWords> = std::iter::once(&sector.baked).chain(&sector.instances).collect();
    let lanes: Vec<StagingLane<'_>> = geometries
      .iter()
      .flat_map(|geometry| [Self::get_vertices(geometry), StagingLane::new(&geometry.indices)])
      .collect();
    let StagedLanes { pages, lanes } = uploads.stage_lanes("sector", &lanes)?;
    let mut lanes = lanes.into_iter();
    let mut sources = std::iter::from_fn(|| {
      Some(StaticGeometrySource::Staged {
        vertices: lanes.next()?,
        indices: lanes.next()?,
      })
    });
    let baked: StaticGeometrySource<'static> = sources.next().unwrap_or(StaticGeometrySource::EMPTY);

    Ok(Self {
      records: StaticSectorBuilder::build(&sector, descriptors, baked, sources.collect()),
      bytes: sector.package.buffer.len() as u64,
      pages,
      structures: None,
    })
  }

  /// Returns a geometry's vertices as elements of a whole vertex, so none is split between pages.
  fn get_vertices(geometry: &StaticGeometryWords) -> StagingLane<'_> {
    let size: u64 = u64::from(VertexLayout::STRIDE) * size_of::<u32>() as u64;

    StagingLane {
      bytes: bytemuck::cast_slice(&geometry.words),
      size,
      stride: size,
    }
  }

  /// Creates its acceleration structures, for a scene that is traced, so the render thread only builds them.
  pub(crate) fn create_structures(&mut self, device: &wgpu::Device) {
    let writer: &StaticSceneWriter<'_> = &self.records.writer;

    self.structures = Some(TraceStructures::new(
      device,
      &writer.trace_geometries,
      &writer.trace_groups,
    ));
  }

  /// Returns the size of its staging buffers in bytes.
  pub(crate) fn get_staging_bytes(&self) -> u64 {
    self.pages.iter().map(StagingBuffer::get_size).sum()
  }
}
