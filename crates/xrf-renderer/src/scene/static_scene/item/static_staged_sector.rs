use xrf_error::{XrfError, XrfResult};
use xrf_material::XraySurfaceDescriptor;
use xrf_renderer_contract::{StaticGeometryWords, StaticLayout, StaticSector, StaticVertexWords};
use xrf_renderer_core::{StagingBuffer, UploadContext};
use xrf_visual::{SectorInstanceGroup, SectorPackage, SectorProgressive, SectorSurface, VisualDrawRange};

use crate::scene::static_scene::draw::static_class::StaticClass;
use crate::scene::static_scene::geometry::static_geometry_source::StaticGeometrySource;
use crate::scene::static_scene::item::static_staged_range::StaticStagedRange;
use crate::scene::static_scene::surface::build::static_surface_builder::StaticSurfaceBuilder;
use crate::scene::static_scene::trace::static_trace_density::StaticTraceDensity;

/// Sector prepared on a loader thread, with its geometry in one staging buffer, so adding it only records GPU copies.
///
/// Also holds the density words of its cut-out triangles and the sway reach of its trees, measured from the geometry.
/// The geometry words themselves are freed once staged.
pub(crate) struct StaticStagedSector {
  pub package: SectorPackage,
  /// `None` for a sector without geometry.
  staging: Option<StagingBuffer>,
  baked: StaticStagedRange,
  /// Range of each instanced mesh, in package order.
  instances: Vec<StaticStagedRange>,
  /// Triangle density words of each baked section; empty unless it is cut out and within the sector's indices.
  section_densities: Vec<Vec<u32>>,
  /// Triangle density words of each instanced mesh's finest band; empty unless it is cut out.
  instance_densities: Vec<Vec<u32>>,
  /// Farthest reach of each instanced mesh's vertices from its foot, weighted by rigidity
  /// (`StaticVertexWords::measure_sway_reach`); zero outside the tree layout.
  sway_reaches: Vec<f32>,
}

impl StaticStagedSector {
  /// Writes `sector`'s geometry into a staging buffer from `uploads` and measures its densities and sway reach, taking
  /// surface classes from `descriptors`, the level's shader table.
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
    let StaticSector {
      package,
      baked,
      instances,
    } = sector;
    let geometries: Vec<&StaticGeometryWords> = std::iter::once(&baked).chain(&instances).collect();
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
        package.description.sector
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
    let is_cut_out = |surface: &SectorSurface| -> bool {
      StaticSurfaceBuilder::plan(surface, descriptors.get(surface.shader_id as usize))
        .is_some_and(|plan| plan.class == StaticClass::CutOut)
    };
    let measure = |layout: StaticLayout, geometry: &StaticGeometryWords, band: VisualDrawRange| -> Vec<u32> {
      geometry
        .indices
        .get(band.start as usize..band.start as usize + band.count as usize)
        .map_or_else(Vec::new, |indices| {
          StaticTraceDensity::measure(layout, &geometry.words, indices)
        })
    };
    let section_densities: Vec<Vec<u32>> = package
      .description
      .sections
      .iter()
      .map(|section| {
        if is_cut_out(&section.surface) {
          measure(StaticLayout::Baked, &baked, section.draw)
        } else {
          Vec::new()
        }
      })
      .collect();
    let instance_densities: Vec<Vec<u32>> = package
      .description
      .instances
      .iter()
      .zip(&instances)
      .map(|(group, geometry)| {
        if is_cut_out(&group.surface) {
          measure(
            StaticSector::get_instance_layout(&group.geometry),
            geometry,
            Self::list_bands(group).bands[0],
          )
        } else {
          Vec::new()
        }
      })
      .collect();
    let sway_reaches: Vec<f32> = package
      .description
      .instances
      .iter()
      .map(|group| {
        if StaticSector::get_instance_layout(&group.geometry) == StaticLayout::Tree {
          StaticVertexWords::measure_sway_reach(&group.geometry, &package.buffer)
        } else {
          0.0
        }
      })
      .collect();

    Ok(Self {
      package,
      staging,
      baked: ranges[0],
      instances: ranges[1..].to_vec(),
      section_densities,
      instance_densities,
      sway_reaches,
    })
  }
  /// Returns the size of its staging buffer in bytes.
  pub(crate) fn get_staging_bytes(&self) -> u64 {
    self.staging.as_ref().map_or(0, StagingBuffer::get_size)
  }

  /// Returns the progressive bands of an instanced group, finest first, and their shared slide windows. A group without
  /// bands has one band of its whole geometry in one window.
  pub(crate) fn list_bands(group: &SectorInstanceGroup) -> SectorProgressive {
    match &group.progressive {
      Some(progressive) if !progressive.bands.is_empty() => SectorProgressive {
        windows: progressive.windows.max(1),
        bands: progressive.bands.clone(),
      },
      _ => SectorProgressive {
        windows: 1,
        bands: vec![VisualDrawRange {
          start: 0,
          count: group.geometry.index_count,
        }],
      },
    }
  }

  /// Gives its staging buffer back once the GPU finishes `encoder`, submitted after the sector's queued copies.
  pub(crate) fn recall(self, encoder: &wgpu::CommandEncoder) {
    if let Some(staging) = self.staging {
      staging.recall(encoder);
    }
  }

  /// Returns the source of the baked sections' geometry.
  pub(crate) fn get_baked(&self) -> StaticGeometrySource<'_> {
    self.get_source(self.baked)
  }

  /// Returns the source of an instanced mesh's geometry.
  pub(crate) fn get_instance(&self, mesh: u32) -> StaticGeometrySource<'_> {
    self.get_source(self.instances[mesh as usize])
  }

  /// Returns a baked section's triangle density words; empty unless it is cut out and within the sector's indices.
  pub(crate) fn get_section_densities(&self, section: usize) -> &[u32] {
    &self.section_densities[section]
  }

  /// Returns the triangle density words of an instanced mesh's finest band; empty unless it is cut out.
  pub(crate) fn get_instance_densities(&self, mesh: u32) -> &[u32] {
    &self.instance_densities[mesh as usize]
  }

  /// Returns the sway reach of an instanced mesh from its foot; zero for one that does not sway.
  pub(crate) fn get_sway_reach(&self, mesh: u32) -> f32 {
    self.sway_reaches[mesh as usize]
  }

  fn get_source(&self, range: StaticStagedRange) -> StaticGeometrySource<'_> {
    match &self.staging {
      Some(staging) => StaticGeometrySource::Staged {
        buffer: staging.get_buffer(),
        vertex_offset: range.vertex_offset,
        index_offset: range.index_offset,
        vertex_count: range.vertex_count,
        index_count: range.index_count,
      },
      None => StaticGeometrySource::Host {
        words: &[],
        indices: &[],
      },
    }
  }
}
