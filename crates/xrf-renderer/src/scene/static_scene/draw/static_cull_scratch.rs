use xrf_error::{XrfError, XrfResult};

use crate::frame::frame_encoder::FrameEncoder;
use crate::scene::static_scene::draw::static_batch::StaticBatch;
use crate::scene::static_scene::draw::static_region::StaticRegion;
use crate::scene::static_scene::geometry::static_geometry::StaticGeometry;

/// Shared starting state for every cull of a static scene: each draw list's region of the visible list, and the
/// templates a cull's draw and late arguments are reset from.
///
/// Each cull (`StaticViewCull`, a view's `ShadowCulls`) writes its own lists and arguments.
pub(crate) struct StaticCullScratch {
  pub regions: wgpu::Buffer,
  /// Initial draw arguments of every batch, copied into a cull's own before it runs.
  pub args_template: wgpu::Buffer,
  /// Initial late draw arguments, copied into a camera cull's own before it runs.
  pub late_template: wgpu::Buffer,
  /// Entries of the visible list each draw list may need: its clusters, once per place that draws them.
  capacities: [u32; StaticBatch::LIST_COUNT],
  /// Capacities the regions and templates were last written for.
  written: Option<[u32; StaticBatch::LIST_COUNT]>,
  /// Entries in the visible list, and in the candidate list.
  list_capacity: u32,
}

impl StaticCullScratch {
  /// Byte offset of the cull's counts, after every draw list's arguments.
  pub(crate) const STATS_OFFSET: u64 = (StaticBatch::LIST_COUNT * 16) as u64;

  /// Byte offset of the impostors' draw arguments, after the cull's counts.
  pub(crate) const IMPOSTOR_ARGS_OFFSET: u64 = Self::STATS_OFFSET + 16;

  /// Byte offset of the late phase's dispatch, after every draw list's late arguments.
  pub(crate) const LATE_DISPATCH_OFFSET: u64 = (StaticBatch::LIST_COUNT * 16) as u64;

  /// Size of a cull's draw arguments in bytes.
  pub(crate) const ARGS_SIZE: u64 = Self::IMPOSTOR_ARGS_OFFSET + 16;

  /// Size in bytes of the late draw arguments, with the late dispatch and the candidate count.
  pub(crate) const LATE_SIZE: u64 = Self::LATE_DISPATCH_OFFSET + 16;

  /// Size of a visible list entry in bytes.
  pub(crate) const ENTRY_BYTES: u64 = 8;

  /// Most copies of the visible list in one frame's buffer, one a slot of a shadow cull (`ShadowCulls`).
  pub(crate) const MOST_LIST_COPIES: u64 = 8;

  pub(crate) fn new(device: &wgpu::Device) -> Self {
    let buffer = |label: &str, size: u64, usage: wgpu::BufferUsages| {
      device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size,
        usage,
        mapped_at_creation: false,
      })
    };
    let template: wgpu::BufferUsages = wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::COPY_DST;

    Self {
      regions: buffer(
        "static regions",
        (StaticBatch::LIST_COUNT * size_of::<StaticRegion>()) as u64,
        wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
      ),
      args_template: buffer("static draw arguments template", Self::ARGS_SIZE, template),
      late_template: buffer("static late draw arguments template", Self::LATE_SIZE, template),
      capacities: [0; StaticBatch::LIST_COUNT],
      written: None,
      list_capacity: 0,
    }
  }

  /// Fails when an item's clusters would grow the visible list, times `MOST_LIST_COPIES`, past the device's storage
  /// binding limit. Called before the item allocates anything.
  pub(crate) fn check_capacities(&self, device: &wgpu::Device, added: &[u32; StaticBatch::LIST_COUNT]) -> XrfResult {
    let limits: wgpu::Limits = device.limits();
    let entries: u64 = self
      .capacities
      .iter()
      .zip(added)
      .map(|(total, added)| u64::from(*total) + u64::from(*added))
      .sum();
    let region: u64 =
      (entries.max(1) * Self::ENTRY_BYTES).next_multiple_of(u64::from(limits.min_storage_buffer_offset_alignment));
    let bytes: u64 = region * Self::MOST_LIST_COPIES;
    let most: u64 = limits.max_buffer_size.min(limits.max_storage_buffer_binding_size);

    if bytes > most {
      return Err(XrfError::internal(format!(
        "The static scene's visible list would take {bytes} bytes, past the {most} one GPU buffer holds"
      )));
    }

    Ok(())
  }

  /// Adds an item's clusters to each draw list's capacity.
  pub(crate) fn add_capacities(&mut self, capacities: &[u32; StaticBatch::LIST_COUNT]) {
    for (total, added) in self.capacities.iter_mut().zip(capacities) {
      *total += added;
    }
  }

  /// Subtracts an item's clusters from each draw list's capacity.
  pub(crate) fn remove_capacities(&mut self, capacities: &[u32; StaticBatch::LIST_COUNT]) {
    for (total, removed) in self.capacities.iter_mut().zip(capacities) {
      *total -= removed;
    }
  }

  /// Rewrites the regions and templates when the capacities changed since the last write.
  pub(crate) fn prepare(&mut self, encoder: &mut FrameEncoder) {
    if self.written != Some(self.capacities) {
      self.write(encoder);
    }
  }

  /// Resets one cull's draw arguments, at `offset` in a buffer shared by several culls.
  pub(crate) fn reset_args_at(&self, encoder: &mut wgpu::CommandEncoder, args: &wgpu::Buffer, offset: u64) {
    encoder.copy_buffer_to_buffer(&self.args_template, 0, args, offset, Self::ARGS_SIZE);
  }

  /// Returns the entries in the visible list, and in the candidate list.
  pub(crate) fn get_list_capacity(&self) -> u32 {
    self.list_capacity
  }

  /// Returns the size in bytes of one copy of the visible list, at least one entry.
  pub(crate) fn get_list_bytes(&self) -> u64 {
    u64::from(self.list_capacity.max(1)) * Self::ENTRY_BYTES
  }

  /// Writes each draw list's region of the visible list and the templates of the draw arguments.
  fn write(&mut self, encoder: &mut FrameEncoder) {
    let mut base: u32 = 0;
    let mut regions: Vec<StaticRegion> = Vec::with_capacity(StaticBatch::LIST_COUNT);
    let mut args: Vec<u32> = Vec::with_capacity(StaticBatch::LIST_COUNT * 4 + 8);
    let mut late: Vec<u32> = Vec::with_capacity(StaticBatch::LIST_COUNT * 4 + 4);

    for capacity in self.capacities {
      regions.push(StaticRegion { base, capacity });
      // Each visible cluster is one instance, whose index finds its entry. The late draw's first instance is set after
      // the early phase has counted its own.
      args.extend_from_slice(&[StaticGeometry::CLUSTER_VERTICES, 0, 0, base]);
      late.extend_from_slice(&[StaticGeometry::CLUSTER_VERTICES, 0, 0, base]);
      base += capacity;
    }

    // The cull's counts, then the impostors' draw, one quad each.
    args.extend_from_slice(&[0; 4]);
    args.extend_from_slice(&[6, 0, 0, 0]);
    late.extend_from_slice(&[0, 1, 1, 0]);

    self.list_capacity = base;
    encoder.write_buffer(&self.regions, 0, bytemuck::cast_slice(&regions));
    encoder.write_buffer(&self.args_template, 0, bytemuck::cast_slice(&args));
    encoder.write_buffer(&self.late_template, 0, bytemuck::cast_slice(&late));
    self.written = Some(self.capacities);
  }
}
