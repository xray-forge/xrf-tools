use xrf_error::{XrfError, XrfResult};
use xrf_material::XraySurfaceDescriptor;
use xrf_renderer_contract::{StaticGeometryWords, StaticLayout, StaticSector, StaticVertexWords};
use xrf_visual::{SectorInstanceGroup, SectorPackage, SectorProgressive, SectorSurface, VisualDrawRange};

use crate::scene::static_scene::draw::static_class::StaticClass;
use crate::scene::static_scene::geometry::static_geometry_source::StaticGeometrySource;
use crate::scene::static_scene::item::static_staged_range::StaticStagedRange;
use crate::scene::static_scene::surface::build::static_surface_builder::StaticSurfaceBuilder;
use crate::scene::static_scene::trace::static_trace_density::StaticTraceDensity;

/// A sector the world posted, made ready by a loader thread: its baked and instanced geometry written into one staging
/// buffer, so taking it in records copies on the GPU and copies no geometry on the render thread, and what its geometry
/// and shader table alone decide measured beside it, its cut-out triangles' density words and how far its trees sway.
/// Its geometry words are let go once staged, so a sector waiting to be taken holds its package and staging buffer.
pub(crate) struct StaticStagedSector {
  pub package: SectorPackage,
  /// None for a sector whose geometries hold nothing.
  staging: Option<wgpu::Buffer>,
  baked: StaticStagedRange,
  /// Each instanced mesh's, in the package's order.
  instances: Vec<StaticStagedRange>,
  /// Each baked section's triangle density words: for a cut-out section drawing within the sector's indices, else none.
  section_densities: Vec<Vec<u32>>,
  /// Each instanced mesh's finest band's triangle density words: for a cut-out mesh, else none.
  instance_densities: Vec<Vec<u32>>,
  /// How far each instanced mesh's vertices reach from its foot, each weighted by its rigidity
  /// (`StaticVertexWords::measure_sway_reach`); nought for one not of the tree layout, which does not sway.
  sway_reaches: Vec<f32>,
}

impl StaticStagedSector {
  /// Writes `sector`'s geometries into a staging buffer of `device` and measures what its geometry decides, its
  /// surfaces' classes read from `descriptors`, the level's shader table, as the scene reads them. Safe on any thread:
  /// it holds no lock of the queue.
  ///
  /// # Errors
  ///
  /// Returns an error when the sector's geometry is past the largest buffer the device makes.
  pub(crate) fn stage(
    device: &wgpu::Device,
    sector: StaticSector,
    descriptors: &[XraySurfaceDescriptor],
  ) -> XrfResult<Self> {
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

    if bytes > device.limits().max_buffer_size {
      return Err(XrfError::invalid(format!(
        "Sector {} stages {bytes} bytes of geometry, past the device's {}",
        package.description.sector,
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
  /// Bytes its staging buffer holds until the scene takes it in.
  pub(crate) fn get_staging_bytes(&self) -> u64 {
    self.staging.as_ref().map_or(0, wgpu::Buffer::size)
  }

  /// The progressive bands of an instanced group, finest first, and the slide windows they share; one band of its whole
  /// geometry in one window for a group with none.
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

  /// Its baked sections' geometry, as the scene's writer reads it.
  pub(crate) fn get_baked(&self) -> StaticGeometrySource<'_> {
    self.get_source(self.baked)
  }

  /// An instanced mesh's geometry, as the scene's writer reads it.
  pub(crate) fn get_instance(&self, mesh: u32) -> StaticGeometrySource<'_> {
    self.get_source(self.instances[mesh as usize])
  }

  /// A baked section's triangle density words; none unless it is cut out and draws within the sector's indices.
  pub(crate) fn get_section_densities(&self, section: usize) -> &[u32] {
    &self.section_densities[section]
  }

  /// An instanced mesh's finest band's triangle density words; none unless it is cut out.
  pub(crate) fn get_instance_densities(&self, mesh: u32) -> &[u32] {
    &self.instance_densities[mesh as usize]
  }

  /// How far an instanced mesh sways from its foot; nought for one that does not.
  pub(crate) fn get_sway_reach(&self, mesh: u32) -> f32 {
    self.sway_reaches[mesh as usize]
  }

  fn get_source(&self, range: StaticStagedRange) -> StaticGeometrySource<'_> {
    match &self.staging {
      Some(buffer) => StaticGeometrySource::Staged {
        buffer,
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
