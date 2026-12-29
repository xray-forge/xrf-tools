use std::sync::{Mutex, MutexGuard, PoisonError};

/// Mapped staging buffers whose copies the GPU finished, ready to be written again.
///
/// They are freed only to make room for a new one, or by `UploadContext::trim`: freeing holds the device's allocator
/// for milliseconds, which a frame making anything of its own would wait out.
#[derive(Debug, Default)]
pub(super) struct StagingPool {
  /// The longest idle first.
  idle: Mutex<Vec<wgpu::Buffer>>,
}

impl StagingPool {
  /// Bytes of a full page (`UploadContext::stage_lanes`), and the largest buffer rounded up.
  ///
  /// The driver holds other threads' requests while it makes or frees a buffer, for longer the larger it is: some 40 ms
  /// for a level's largest sector in one buffer. A page is quick to make, and any later upload can reuse it.
  pub(super) const PAGE: u64 = 16 * 1024 * 1024;
  /// Smallest buffer made, in bytes.
  const SMALLEST: u64 = 64 * 1024;
  /// Most bytes left idle beside a new buffer, about what loads may hold staged at once.
  const MOST_IDLE: u64 = 256 * 1024 * 1024;
  /// Most bytes a trim leaves idle, enough for what play streams in.
  const MOST_KEPT: u64 = 64 * 1024 * 1024;

  /// Returns the size of the buffer to make for `size` bytes, rounded up by at most a quarter so uploads of similar
  /// sizes share buffers. One larger than a page takes its own size, so it stays within the device's limit.
  pub(super) fn get_capacity(size: u64) -> u64 {
    if size > Self::PAGE {
      return size;
    }

    let size: u64 = size.max(Self::SMALLEST);

    size.next_multiple_of(size.next_power_of_two() / 8)
  }

  /// Takes the smallest idle buffer that holds `size` bytes and is at most twice the size made for them.
  pub(super) fn take(&self, size: u64) -> Option<wgpu::Buffer> {
    let most: u64 = Self::get_capacity(size) * 2;
    let mut idle: MutexGuard<'_, Vec<wgpu::Buffer>> = self.lock();
    let (index, _) = idle
      .iter()
      .enumerate()
      .filter(|(_, buffer)| (size..=most).contains(&buffer.size()))
      .min_by_key(|(_, buffer)| buffer.size())?;

    Some(idle.remove(index))
  }

  /// Keeps a mapped `buffer` for another upload.
  pub(super) fn put(&self, buffer: wgpu::Buffer) {
    self.lock().push(buffer);
  }

  /// Takes the longest idle buffers, to be freed before one of `size` bytes is made, until it fits within `MOST_IDLE`.
  pub(super) fn take_excess(&self, size: u64) -> Vec<wgpu::Buffer> {
    self.take_beyond(Self::MOST_IDLE.saturating_sub(size))
  }

  /// Takes the longest idle buffers a trim frees.
  pub(super) fn take_trimmed(&self) -> Vec<wgpu::Buffer> {
    self.take_beyond(Self::MOST_KEPT)
  }

  /// Returns whether a trim would free any buffer.
  pub(super) fn is_trimmable(&self) -> bool {
    Self::count_bytes(&self.lock()) > Self::MOST_KEPT
  }

  /// Takes the longest idle buffers until at most `most` bytes stay idle.
  fn take_beyond(&self, most: u64) -> Vec<wgpu::Buffer> {
    let mut idle: MutexGuard<'_, Vec<wgpu::Buffer>> = self.lock();
    let mut held: u64 = Self::count_bytes(&idle);
    let excess: usize = idle
      .iter()
      .take_while(|buffer| {
        let is_over: bool = held > most;

        held -= buffer.size();

        is_over
      })
      .count();

    idle.drain(..excess).collect()
  }

  fn count_bytes(idle: &[wgpu::Buffer]) -> u64 {
    idle.iter().map(wgpu::Buffer::size).sum()
  }

  fn lock(&self) -> MutexGuard<'_, Vec<wgpu::Buffer>> {
    self.idle.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
