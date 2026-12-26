use crate::feature::scene::grass::build::grass_build_size::GrassBuildSize;

/// Words of a cached slot's key.
const KEY_WORDS: u64 = 4;

/// Ring of planted slots and item lists of one size, `CDetailManager`'s cache on the GPU. It starts zeroed, and no
/// planting runs under generation 0, so every cell starts stale.
pub(crate) struct GrassBuild {
  pub size: GrassBuildSize,
  /// The ring: a key a cell, a vector a cell (its ground's middle and half height, hemisphere and sun), and two vectors
  /// a cached tuft.
  pub keys: wgpu::Buffer,
  pub shapes: wgpu::Buffer,
  pub cached: wgpu::Buffer,
  /// Stale cells a band, then the schedule: the band the frame's planting stops in, its remaining budget and its
  /// tickets.
  pub band_counts: wgpu::Buffer,
  pub schedule: wgpu::Buffer,
  /// The frame's items as planted, the model of each, and the items sorted by model for the draws.
  pub planted: wgpu::Buffer,
  pub planted_models: wgpu::Buffer,
  pub sorted: wgpu::Buffer,
  /// Indirect dispatch of the sort, written by `cs_arrange`.
  pub sort_dispatch: wgpu::Buffer,
}

impl GrassBuild {
  /// Creates a zeroed ring and lists of `size`.
  pub(crate) fn new(device: &wgpu::Device, size: GrassBuildSize) -> Self {
    let buffer = |label: &str, bytes: u64| -> wgpu::Buffer {
      device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: bytes.max(4).next_multiple_of(4),
        usage: wgpu::BufferUsages::STORAGE,
        mapped_at_creation: false,
      })
    };
    let cells: u64 = u64::from(size.cells);

    Self {
      size,
      keys: buffer("grass keys", cells * KEY_WORDS * 4),
      shapes: buffer("grass cell shapes", cells * 16),
      cached: buffer(
        "grass cached tufts",
        cells * u64::from(size.per_cell) * GrassBuildSize::ITEM_BYTES,
      ),
      band_counts: buffer("grass band counts", u64::from(size.bands) * 4),
      schedule: buffer("grass schedule", 12),
      planted: buffer("grass planted", u64::from(size.capacity) * GrassBuildSize::ITEM_BYTES),
      planted_models: buffer("grass planted models", u64::from(size.capacity) * 4),
      sorted: buffer("grass sorted", u64::from(size.capacity) * GrassBuildSize::ITEM_BYTES),
      sort_dispatch: device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("grass sort dispatch"),
        size: 12,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::INDIRECT,
        mapped_at_creation: false,
      }),
    }
  }
}
