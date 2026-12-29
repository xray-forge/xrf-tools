use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use xrf_error::XrfResult;

use crate::alloc::buffer_init::BufferInit;
use crate::alloc::staged_lane::StagedLane;
use crate::alloc::staged_lanes::StagedLanes;
use crate::alloc::staged_piece::StagedPiece;
use crate::alloc::staging_buffer::StagingBuffer;
use crate::alloc::staging_lane::StagingLane;
use crate::alloc::staging_page::StagingPage;
use crate::alloc::staging_page_part::StagingPagePart;
use crate::alloc::staging_pool::StagingPool;

/// Device for loader threads, which stage uploads in reused buffers and make GPU resources one at a time.
///
/// A device makes one resource at a time anyway, in the order asked, so loaders asking together would hold the render
/// thread's own request behind all of theirs. Clones share the buffers and the turn.
#[derive(Clone, Debug)]
pub struct UploadContext {
  device: wgpu::Device,
  staging: Arc<StagingPool>,
  /// Turn of the loader making a resource. The render thread never takes it.
  turn: Arc<Mutex<()>>,
}

impl UploadContext {
  /// Creates a context on `device` without staging buffers.
  pub fn new(device: &wgpu::Device) -> Self {
    Self {
      device: device.clone(),
      staging: Arc::default(),
      turn: Arc::default(),
    }
  }

  /// Returns the device, for its limits and error scopes.
  pub fn get_device(&self) -> &wgpu::Device {
    &self.device
  }

  /// Creates a buffer once no other loader makes a resource.
  pub fn create_buffer(&self, descriptor: &wgpu::BufferDescriptor<'_>) -> wgpu::Buffer {
    let _turn: MutexGuard<'_, ()> = self.take_turn();

    self.device.create_buffer(descriptor)
  }

  /// Creates a texture once no other loader makes a resource.
  pub fn create_texture(&self, descriptor: &wgpu::TextureDescriptor<'_>) -> wgpu::Texture {
    let _turn: MutexGuard<'_, ()> = self.take_turn();

    self.device.create_texture(descriptor)
  }

  /// Returns whether [`Self::trim`] would free anything.
  pub fn is_trimmable(&self) -> bool {
    self.staging.is_trimmable()
  }

  /// Frees the staging buffers a finished load left idle, all but what play needs. Call it on a loader thread.
  ///
  /// It takes the loaders' turn for one buffer at a time, so no request waits for all of them.
  pub fn trim(&self) {
    for buffer in self.staging.take_trimmed() {
      let _turn: MutexGuard<'_, ()> = self.take_turn();

      drop(buffer);
    }
  }

  /// Returns a staging buffer whose first `size` bytes are written by `fill`, for copies recorded later. The rest of
  /// it, and what `fill` leaves out, may hold an earlier upload.
  ///
  /// `size` is a positive multiple of four, and `label` names the upload in errors.
  ///
  /// # Errors
  ///
  /// Returns an error when the device is lost or cannot make the buffer.
  pub(super) fn stage(
    &self,
    label: &str,
    size: u64,
    fill: impl FnOnce(&mut wgpu::BufferViewMut),
  ) -> XrfResult<StagingBuffer> {
    let buffer: wgpu::Buffer = self.staging.take(size).unwrap_or_else(|| {
      let capacity: u64 = StagingPool::get_capacity(size);
      let _turn: MutexGuard<'_, ()> = self.take_turn();

      drop(self.staging.take_excess(capacity));

      BufferInit::create_mapped(
        &self.device,
        Some("staging"),
        capacity,
        wgpu::BufferUsages::MAP_WRITE | wgpu::BufferUsages::COPY_SRC,
      )
    });
    let filled: Result<(), wgpu::MapRangeError> = BufferInit::fill(&buffer, size, fill);

    BufferInit::check(buffer, filled, label).map(|buffer| StagingBuffer::new(buffer, Arc::clone(&self.staging)))
  }

  /// Stages `lanes` in as many buffers of a page's size as they need, for copies recorded later. Data of any size goes
  /// up so without a large buffer, which holds the render thread up while it is made and freed.
  ///
  /// `label` names the upload in errors.
  ///
  /// # Errors
  ///
  /// Returns an error when the device is lost or cannot make a buffer.
  pub fn stage_lanes(&self, label: &str, lanes: &[StagingLane<'_>]) -> XrfResult<StagedLanes> {
    let mut staged: StagedLanes = StagedLanes {
      pages: Vec::new(),
      lanes: vec![StagedLane::default(); lanes.len()],
    };

    for StagingPage { size, parts } in StagingPage::lay(lanes, StagingPool::PAGE) {
      let page: StagingBuffer = self.stage(label, size, |mapped| {
        for part in &parts {
          let lane: &StagingLane<'_> = &lanes[part.lane];
          let [start, end]: [usize; 2] = [part.offset, part.offset + part.count * lane.stride].map(|at| at as usize);

          lane.write(part.first, part.count, mapped.slice(start..end));
        }
      })?;

      for StagingPagePart {
        lane,
        offset,
        first,
        count,
      } in parts
      {
        let lane: &mut StagedLane = &mut staged.lanes[lane];

        lane.count += count as u32;
        lane.pieces.push(StagedPiece {
          buffer: page.get_buffer().clone(),
          offset,
          first: first as u32,
          count: count as u32,
        });
      }

      staged.pages.push(page);
    }

    Ok(staged)
  }

  fn take_turn(&self) -> MutexGuard<'_, ()> {
    self.turn.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
