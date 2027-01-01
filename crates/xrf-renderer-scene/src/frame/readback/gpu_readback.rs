#[cfg(any(test, feature = "fixtures"))]
use std::cell::RefCell;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Mutex, PoisonError, Weak};

use xrf_error::{XrfError, XrfResult};

use crate::frame::readback::pool::idle_readbacks::IdleReadbacks;

/// Buffer states: free, copy recorded but not submitted, mapping requested, mapped, and mapping failed.
const FREE: u8 = 0;
const RECORDED: u8 = 1;
const MAPPING: u8 = 2;
const MAPPED: u8 = 3;
const FAILED: u8 = 4;

#[cfg(any(test, feature = "fixtures"))]
thread_local! {
  /// States of the copies this thread requested.
  static REQUESTED: RefCell<Vec<Arc<AtomicU8>>> = const { RefCell::new(Vec::new()) };
}

/// GPU-to-CPU copy buffer read without waiting: it is mapped once a later poll reports its frame done, then read and
/// freed.
///
/// The state is shared, so another thread may read and free it once mapped. A buffer leased from a `ReadbackPool`
/// returns to the pool when dropped, unless a copy into it is still pending.
#[derive(Debug)]
pub struct GpuReadback {
  buffer: wgpu::Buffer,
  state: Arc<AtomicU8>,
  /// Pool's idle buffers to return to; dangling for a buffer without a pool.
  home: Weak<Mutex<IdleReadbacks>>,
}

impl GpuReadback {
  /// Creates a buffer of `size` bytes that belongs to no pool.
  pub(crate) fn new(device: &wgpu::Device, label: &str, size: u64) -> Self {
    Self::new_leased(Self::create_buffer(device, label, size), Weak::new())
  }

  /// Wraps a pool's `buffer`, which returns to `home` when dropped.
  pub(crate) fn new_leased(buffer: wgpu::Buffer, home: Weak<Mutex<IdleReadbacks>>) -> Self {
    Self {
      buffer,
      state: Arc::new(AtomicU8::new(FREE)),
      home,
    }
  }

  /// Creates a mappable buffer of `size` bytes as a copy destination.
  pub fn create_buffer(device: &wgpu::Device, label: &str, size: u64) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
      label: Some(label),
      size,
      usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
      mapped_at_creation: false,
    })
  }

  pub(crate) fn get_buffer(&self) -> &wgpu::Buffer {
    &self.buffer
  }

  /// Returns whether no copy is pending, so a new one may be recorded.
  pub fn is_free(&self) -> bool {
    self.state.load(Ordering::Acquire) == FREE
  }

  /// Returns whether a copy was recorded but not yet requested.
  pub fn is_recorded(&self) -> bool {
    self.state.load(Ordering::Acquire) == RECORDED
  }

  /// Returns whether mapping finished or failed, so `take` returns a result.
  pub fn is_back(&self) -> bool {
    matches!(self.state.load(Ordering::Acquire), MAPPED | FAILED)
  }

  /// Marks a copy as recorded in this frame's commands.
  pub(crate) fn mark_recorded(&self) {
    self.state.store(RECORDED, Ordering::Release);
  }

  /// Frees the buffer when its recorded copy was never submitted.
  pub fn abandon(&self) {
    let _ = self
      .state
      .compare_exchange(RECORDED, FREE, Ordering::AcqRel, Ordering::Acquire);
  }

  /// Requests the mapping of the copy recorded with the frame just submitted.
  pub fn request(&self) {
    if self.state.load(Ordering::Acquire) == RECORDED {
      let state: Arc<AtomicU8> = Arc::clone(&self.state);

      self.state.store(MAPPING, Ordering::Release);

      #[cfg(any(test, feature = "fixtures"))]
      REQUESTED.with_borrow_mut(|requested| requested.push(Arc::clone(&self.state)));

      self.buffer.slice(..).map_async(wgpu::MapMode::Read, move |result| {
        state.store(if result.is_ok() { MAPPED } else { FAILED }, Ordering::Release);
      });
    }
  }

  /// Returns whether a copy this thread requested is still pending.
  #[cfg(any(test, feature = "fixtures"))]
  pub fn is_any_pending() -> bool {
    REQUESTED.with_borrow_mut(|requested| {
      requested.retain(|state| state.load(Ordering::Acquire) == MAPPING);

      !requested.is_empty()
    })
  }

  /// Reads the copied bytes and frees the buffer, or returns `None` while the copy is pending.
  pub fn take<R>(&self, read: impl FnOnce(&[u8]) -> R) -> Option<XrfResult<R>> {
    match self.state.load(Ordering::Acquire) {
      MAPPED => {
        let result: XrfResult<R> = self
          .buffer
          .slice(..)
          .get_mapped_range()
          .map(|view| read(&view))
          .map_err(|error| XrfError::internal(format!("Readback: {error}")));

        self.buffer.unmap();
        self.state.store(FREE, Ordering::Release);

        Some(result)
      }
      FAILED => {
        self.state.store(FREE, Ordering::Release);

        Some(Err(XrfError::internal("Readback: the buffer could not be mapped")))
      }
      _ => None,
    }
  }
}

impl Drop for GpuReadback {
  /// Returns a leased buffer to its pool when it is free, or mapped and unmapped here.
  ///
  /// In any other state the buffer is dropped, and wgpu keeps it alive while it is in use.
  fn drop(&mut self) {
    let Some(home) = self.home.upgrade() else {
      return;
    };

    match self.state.load(Ordering::Acquire) {
      FREE => {}
      MAPPED => self.buffer.unmap(),
      _ => return,
    }

    home
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .give(self.buffer.clone());
  }
}
