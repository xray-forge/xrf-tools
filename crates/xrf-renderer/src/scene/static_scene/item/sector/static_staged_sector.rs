use xrf_error::{XrfError, XrfResult};
use xrf_material::XraySurfaceDescriptor;
use xrf_renderer_contract::{StaticGeometryWords, StaticLayout, StaticSector};
use xrf_renderer_core::{StagingBuffer, UploadContext};

use crate::scene::static_scene::geometry::static_geometry_source::StaticGeometrySource;
use crate::scene::static_scene::item::sector::static_sector_builder::StaticSectorBuilder;
use crate::scene::static_scene::item::sector::static_sector_records::StaticSectorRecords;
use crate::scene::static_scene::item::sector::static_staged_range::StaticStagedRange;
use crate::scene::static_scene::item::static_scene_writer::StaticSceneWriter;
use crate::scene::static_scene::trace::static_trace::trace_structures::TraceStructures;

/// Sector prepared on a loader thread: its geometry in one staging buffer, and its records, which move to their ranges
/// once the scene allocated them (`StaticPlacedSector`).
///
/// Its package is freed once staged.
pub(crate) struct StaticStagedSector {
  pub records: StaticSectorRecords,
  /// `None` for a sector without geometry.
  pub staging: Option<StagingBuffer>,
  /// Its acceleration structures, not built yet; `None` unless `create_structures` made them.
  pub structures: Option<TraceStructures>,
  /// Bytes of its package.
  pub bytes: u64,
}

impl StaticStagedSector {
  /// Writes `sector`'s geometry into a staging buffer from `uploads` and builds its records, taking its surfaces from
  /// `descriptors`, the level's shader table.
  ///
  /// Safe on any thread, since it does not lock the queue.
  ///
  /// # Errors
  ///
  /// Returns an error when the geometry exceeds the device's largest buffer, or the device is out of memory or lost.
  pub(crate) fn stage(
    uploads: &UploadContext,
    sector: StaticSector,
    descriptors: &[XraySurfaceDescriptor],
  ) -> XrfResult<Self> {
    let limit: u64 = uploads.get_device().limits().max_buffer_size;
    let geometries: Vec<&StaticGeometryWords> = std::iter::once(&sector.baked).chain(&sector.instances).collect();
    let mut ranges: Vec<StaticStagedRange> = Vec::with_capacity(geometries.len());
    let mut bytes: u64 = 0;

    for geometry in &geometries {
      let vertex_offset: u64 = bytes;

      bytes += size_of_val(geometry.words.as_slice()) as u64;
      ranges.push(StaticStagedRange {
        vertex_offset,
        index_offset: bytes,
        vertex_count: (geometry.words.len() / StaticLayout::STRIDE as usize) as u32,
        index_count: geometry.indices.len() as u32,
      });
      bytes += size_of_val(geometry.indices.as_slice()) as u64;
    }

    if bytes > limit {
      return Err(XrfError::invalid(format!(
        "Sector {} stages {bytes} bytes of geometry, past the device's {limit}",
        sector.package.description.sector
      )));
    }

    let write = |mapped: &mut wgpu::BufferViewMut| {
      for (geometry, range) in geometries.iter().zip(&ranges) {
        let words: &[u8] = bytemuck::cast_slice(&geometry.words);
        let indices: &[u8] = bytemuck::cast_slice(&geometry.indices);

        mapped
          .slice(range.vertex_offset as usize..range.index_offset as usize)
          .copy_from_slice(words);
        mapped
          .slice(range.index_offset as usize..range.index_offset as usize + indices.len())
          .copy_from_slice(indices);
      }
    };
    let staging: Option<StagingBuffer> = (bytes > 0).then(|| uploads.stage("sector", bytes, write)).transpose()?;
    let mut sources = ranges
      .iter()
      .map(|range| StaticGeometrySource::from_staging(staging.as_ref(), *range));
    let baked: StaticGeometrySource<'static> = sources.next().unwrap_or(StaticGeometrySource::EMPTY);

    Ok(Self {
      records: StaticSectorBuilder::build(&sector, descriptors, baked, sources.collect()),
      bytes: sector.package.buffer.len() as u64,
      staging,
      structures: None,
    })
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

  /// Returns the size of its staging buffer in bytes.
  pub(crate) fn get_staging_bytes(&self) -> u64 {
    self.staging.as_ref().map_or(0, StagingBuffer::get_size)
  }
}
