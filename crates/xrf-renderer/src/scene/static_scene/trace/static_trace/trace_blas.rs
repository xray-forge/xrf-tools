use crate::scene::static_scene::trace::static_trace_geometry::StaticTraceGeometry;

/// Bottom-level structure with its triangle count and whether it is built; the top level uses only built ones.
pub(super) struct TraceBlas {
  pub(super) blas: wgpu::Blas,
  /// Measure of its build cost.
  pub(super) triangles: u64,
  pub(super) is_built: bool,
}

impl TraceBlas {
  /// Creates an unbuilt structure for `geometries`.
  pub(super) fn new(device: &wgpu::Device, geometries: &[StaticTraceGeometry]) -> Self {
    let descriptors: Vec<wgpu::BlasTriangleGeometrySizeDescriptor> =
      geometries.iter().map(StaticTraceGeometry::get_size).collect();

    Self {
      triangles: descriptors
        .iter()
        .map(|size| u64::from(size.index_count.unwrap_or(size.vertex_count) / 3))
        .sum(),
      blas: device.create_blas(
        &wgpu::CreateBlasDescriptor {
          label: Some("static trace geometry"),
          flags: wgpu::AccelerationStructureFlags::PREFER_FAST_TRACE,
          update_mode: wgpu::AccelerationStructureUpdateMode::Build,
        },
        wgpu::BlasGeometrySizeDescriptors::Triangles { descriptors },
      ),
      is_built: false,
    }
  }
}
