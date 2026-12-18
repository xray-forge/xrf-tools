use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Mutex, PoisonError, Weak};

use xrf_error::{XrfError, XrfResult};

use crate::frame::readback::pool::idle_readbacks::IdleReadbacks;

/// Free for a copy, a copy recorded but not submitted, a map asked for, a map done, a map refused.
const FREE: u8 = 0;
const RECORDED: u8 = 1;
const MAPPING: u8 = 2;
const MAPPED: u8 = 3;
const FAILED: u8 = 4;

/// A GPU-to-CPU copy buffer read without waiting: mapped once a later poll reports its frame done, then read and freed.
///
/// Its state is shared, so another thread may read and free it once mapped. One leased from a `ReadbackPool` goes back
/// to it when dropped, unless a copy is still on its way into it.
#[derive(Debug)]
pub(crate) struct GpuReadback {
  buffer: wgpu::Buffer,
  state: Arc<AtomicU8>,
  /// The pool's idle buffers it returns to, dangling for one of its own.
  home: Weak<Mutex<IdleReadbacks>>,
}

impl GpuReadback {
  /// A readback of its own, `size` bytes, dropped with it.
  pub(crate) fn new(device: &wgpu::Device, label: &str, size: u64) -> Self {
    Self::new_leased(Self::create_buffer(device, label, size), Weak::new())
  }

  /// A readback over a pool's `buffer`, returned to `home` when dropped.
  pub(crate) fn new_leased(buffer: wgpu::Buffer, home: Weak<Mutex<IdleReadbacks>>) -> Self {
    Self {
      buffer,
      state: Arc::new(AtomicU8::new(FREE)),
      home,
    }
  }

  /// A buffer of `size` bytes a copy goes into and the CPU maps to read.
  pub(crate) fn create_buffer(device: &wgpu::Device, label: &str, size: u64) -> wgpu::Buffer {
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

  /// Whether a copy may go into it: nothing is on its way.
  pub(crate) fn is_free(&self) -> bool {
    self.state.load(Ordering::Acquire) == FREE
  }

  /// Whether a copy into it was recorded with a frame and not yet asked for.
  pub(crate) fn is_recorded(&self) -> bool {
    self.state.load(Ordering::Acquire) == RECORDED
  }

  /// Whether what was copied is back, mapped or refused, so `take` answers.
  pub(crate) fn is_back(&self) -> bool {
    matches!(self.state.load(Ordering::Acquire), MAPPED | FAILED)
  }

  /// Notes a copy into it recorded with this frame's work.
  pub(crate) fn mark_recorded(&self) {
    self.state.store(RECORDED, Ordering::Release);
  }

  /// Frees it of a copy recorded with a frame that was never submitted.
  pub(crate) fn abandon(&self) {
    let _ = self
      .state
      .compare_exchange(RECORDED, FREE, Ordering::AcqRel, Ordering::Acquire);
  }

  /// Asks for the copy recorded with the frame just submitted to be mapped.
  pub(crate) fn request(&self) {
    if self.state.load(Ordering::Acquire) == RECORDED {
      let state: Arc<AtomicU8> = Arc::clone(&self.state);

      self.state.store(MAPPING, Ordering::Release);
      self.buffer.slice(..).map_async(wgpu::MapMode::Read, move |result| {
        state.store(if result.is_ok() { MAPPED } else { FAILED }, Ordering::Release);
      });
    }
  }

  /// Reads what was copied once it is mapped, and frees the buffer for the next copy; nothing while it is on its way.
  pub(crate) fn take<R>(&self, read: impl FnOnce(&[u8]) -> R) -> Option<XrfResult<R>> {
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
  /// Returns a leased buffer to its pool when nothing is on its way into it: free, or mapped and unmapped here. A copy
  /// recorded or mapping, or a map refused, drops the buffer instead, which wgpu keeps alive while it is used.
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
