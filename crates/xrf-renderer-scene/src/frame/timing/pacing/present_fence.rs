#![expect(unsafe_code, reason = "creates, waits for and signals a raw D3D12 fence")]

use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::JoinHandle;
use std::time::Instant;

use windows::Win32::Graphics::Direct3D12::{D3D12_FENCE_FLAG_NONE, ID3D12CommandQueue, ID3D12Device, ID3D12Fence};
use windows::core::Result;
use xrf_job::ThreadPriority;

use crate::frame::timing::pacing::spin_sleep::SpinSleep;

/// Fence that a D3D12 queue waits for and a thread signals at set times.
///
/// The thread signals every value the queue was told to wait for, also after a drop, so the queue never stays blocked.
pub(crate) struct PresentFence {
  fence: ID3D12Fence,
  /// Last value the queue waits for.
  value: u64,
  /// Signals for the thread, which ends when this is dropped.
  signals: Option<Sender<FenceSignal>>,
  thread: Option<JoinHandle<()>>,
  /// Queue whose device owns the fence, and the last field, since Direct3D 12 may be unloaded with it.
  _queue: wgpu::Queue,
}

/// Value to signal and the time to do it.
struct FenceSignal {
  value: u64,
  at: Instant,
}

impl PresentFence {
  /// Creates the fence on the device of `queue`, whose raw queue is `raw`, and starts its thread.
  ///
  /// # Errors
  ///
  /// Returns an error when D3D12 creates no fence or the thread does not start.
  pub(crate) fn new(queue: &wgpu::Queue, raw: &ID3D12CommandQueue) -> Result<Self> {
    let mut device: Option<ID3D12Device> = None;

    // SAFETY: `device` is a live, writable place for the interface D3D12 returns.
    unsafe { raw.GetDevice(&raw mut device) }?;

    let device: ID3D12Device = device.ok_or_else(windows::core::Error::empty)?;
    // SAFETY: a plain creation on a live device.
    let fence: ID3D12Fence = unsafe { device.CreateFence(0, D3D12_FENCE_FLAG_NONE) }?;
    let signalled: ID3D12Fence = fence.clone();
    let (signals, receiver): (Sender<FenceSignal>, Receiver<FenceSignal>) = channel();
    let thread: JoinHandle<()> = std::thread::Builder::new()
      .name("xrf-present-timer".to_owned())
      .spawn(move || Self::run(&signalled, &receiver))?;

    Ok(Self {
      fence,
      value: 0,
      signals: Some(signals),
      thread: Some(thread),
      _queue: queue.clone(),
    })
  }

  /// Makes `queue` wait until `at`.
  ///
  /// # Errors
  ///
  /// Returns an error when the queue refuses the wait, after which it waits for nothing.
  pub(crate) fn hold(&mut self, queue: &ID3D12CommandQueue, at: Instant) -> Result<()> {
    let value: u64 = self.value + 1;

    // SAFETY: the fence and the queue are live and of one device, and the thread signals `value`.
    unsafe { queue.Wait(&self.fence, value) }?;
    self.value = value;

    if let Some(signals) = &self.signals
      && signals.send(FenceSignal { value, at }).is_err()
    {
      Self::signal(&self.fence, value);
    }

    Ok(())
  }

  fn run(fence: &ID3D12Fence, signals: &Receiver<FenceSignal>) {
    ThreadPriority::AboveNormal.set_for_current_thread();

    for FenceSignal { value, at } in signals {
      SpinSleep::until(at);
      Self::signal(fence, value);
    }
  }

  fn signal(fence: &ID3D12Fence, value: u64) {
    // SAFETY: a plain call on a live fence. It fails only on a lost device, whose queue waits for nothing.
    let _ = unsafe { fence.Signal(value) };
  }
}

impl Drop for PresentFence {
  fn drop(&mut self) {
    self.signals = None;

    if let Some(thread) = self.thread.take() {
      let _ = thread.join();
    }
  }
}
