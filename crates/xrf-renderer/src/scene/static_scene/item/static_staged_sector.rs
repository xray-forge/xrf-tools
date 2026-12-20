use xrf_error::{XrfError, XrfResult};
use xrf_renderer_contract::{StaticGeometryWords, StaticLayout, StaticSector};

use crate::scene::static_scene::geometry::static_geometry_source::StaticGeometrySource;
use crate::scene::static_scene::item::static_staged_range::StaticStagedRange;

/// A sector the world posted, its baked and instanced geometry written into one staging buffer by a loader thread, so
/// taking it in records copies on the GPU and copies no geometry on the render thread.
pub(crate) struct StaticStagedSector {
  pub sector: StaticSector,
  /// None for a sector whose geometries hold nothing.
  staging: Option<wgpu::Buffer>,
  baked: StaticStagedRange,
  /// Each instanced mesh's, in the package's order.
  instances: Vec<StaticStagedRange>,
}

impl StaticStagedSector {
  /// Writes `sector`'s geometries into a staging buffer of `device`. Safe on any thread: it holds no lock of the queue.
  ///
  /// # Errors
  ///
  /// Returns an error when the sector's geometry is past the largest buffer the device makes.
  pub(crate) fn stage(device: &wgpu::Device, sector: StaticSector) -> XrfResult<Self> {
    let geometries: Vec<&StaticGeometryWords> = std::iter::once(&sector.baked).chain(&sector.instances).collect();
    let mut ranges: Vec<StaticStagedRange> = Vec::with_capacity(geometries.len());
    let mut bytes: u64 = 0;

    for geometry in &geometries {
      let vertex_offset: u64 = bytes;

      bytes += size_of_val(geometry.words.as_slice()) as u64;
      ranges.push(StaticStagedRange {
        vertex_offset,
        index_offset: bytes,
      });
      bytes += size_of_val(geometry.indices.as_slice()) as u64;
    }

    if bytes > device.limits().max_buffer_size {
      return Err(XrfError::invalid(format!(
        "Sector {} stages {bytes} bytes of geometry, past the device's {}",
        sector.package.description.sector,
        device.limits().max_buffer_size
      )));
    }

    let staging: Option<wgpu::Buffer> = (bytes > 0).then(|| {
      let staging: wgpu::Buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("sector staging"),
        size: bytes,
        usage: wgpu::BufferUsages::MAP_WRITE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: true,
      });

      {
        let mut mapped: wgpu::BufferViewMut = staging
          .slice(..)
          .get_mapped_range_mut()
          .expect("a buffer mapped at its creation");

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
      }

      staging.unmap();

      staging
    });
    let baked: StaticStagedRange = ranges[0];

    Ok(Self {
      sector,
      staging,
      baked,
      instances: ranges[1..].to_vec(),
    })
  }

  /// Its baked sections' geometry, as the scene's writer reads it.
  pub(crate) fn get_baked(&self) -> StaticGeometrySource<'_> {
    self.get_source(&self.sector.baked, self.baked)
  }

  /// An instanced mesh's geometry, as the scene's writer reads it.
  pub(crate) fn get_instance(&self, mesh: u32) -> StaticGeometrySource<'_> {
    self.get_source(&self.sector.instances[mesh as usize], self.instances[mesh as usize])
  }

  fn get_source<'a>(&'a self, geometry: &'a StaticGeometryWords, range: StaticStagedRange) -> StaticGeometrySource<'a> {
    match &self.staging {
      Some(buffer) => StaticGeometrySource::Staged {
        buffer,
        vertex_offset: range.vertex_offset,
        index_offset: range.index_offset,
        vertex_count: (geometry.words.len() / StaticLayout::STRIDE as usize) as u32,
        index_count: geometry.indices.len() as u32,
      },
      None => StaticGeometrySource::Host {
        words: &geometry.words,
        indices: &geometry.indices,
      },
    }
  }
}
