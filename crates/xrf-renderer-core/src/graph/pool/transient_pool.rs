use xrf_collections::HashMap;

use crate::graph::pool::pooled_buffer::PooledBuffer;
use crate::graph::pool::pooled_texture::PooledTexture;
use crate::graph::pool::transient_buffer_key::TransientBufferKey;
use crate::graph::pool::transient_texture_key::TransientTextureKey;
use crate::graph::resource::GraphTextureDescriptor;

/// Textures and buffers behind transients, kept across frames by key.
///
/// A buffer unused for longer than the idle frames is freed. A texture then only counts as idle, and is freed when the
/// idle ones exceed the idle bytes, the longest unused first. Content only some views draw, such as water or glass,
/// therefore finds its textures again; creating one takes over a millisecond at 4K.
pub struct TransientPool {
  textures: HashMap<TransientTextureKey, Vec<PooledTexture>>,
  buffers: HashMap<TransientBufferKey, Vec<PooledBuffer>>,
  frame: u64,
  /// Whether frames age and free nothing (`hold_idle`).
  is_held: bool,
  max_idle_frames: u64,
  max_idle_bytes: u64,
}

impl Default for TransientPool {
  fn default() -> Self {
    Self::new()
  }
}

impl TransientPool {
  /// Frames an unused buffer is kept, and an unused texture is kept before it counts as idle.
  pub const MAX_IDLE_FRAMES: u64 = 30;
  /// Maximum bytes of idle textures, more than a 4K view leaves idle with no water, glass, distortion or lamp in sight.
  pub const MAX_IDLE_BYTES: u64 = 384 << 20;

  pub fn new() -> Self {
    Self {
      textures: HashMap::new(),
      buffers: HashMap::new(),
      frame: 0,
      is_held: false,
      max_idle_frames: Self::MAX_IDLE_FRAMES,
      max_idle_bytes: Self::MAX_IDLE_BYTES,
    }
  }

  pub fn with_max_idle_frames(mut self, frames: u64) -> Self {
    self.max_idle_frames = frames;
    self
  }

  pub fn with_max_idle_bytes(mut self, bytes: u64) -> Self {
    self.max_idle_bytes = bytes;
    self
  }

  /// Returns the number of textures held.
  pub fn get_texture_count(&self) -> usize {
    self.textures.values().map(Vec::len).sum()
  }

  /// Returns the number of buffers held.
  pub fn get_buffer_count(&self) -> usize {
    self.buffers.values().map(Vec::len).sum()
  }

  /// Keeps unused entries however many frames pass while `is_held`, for a while without a view whose next one needs
  /// them again; only `trim_idle` frees them then.
  pub fn hold_idle(&mut self, is_held: bool) {
    self.is_held = is_held;
  }

  /// Starts a frame, freeing the buffers unused for too long and the idle textures over the byte limit.
  pub(crate) fn begin_frame(&mut self) {
    if self.is_held {
      return;
    }

    self.frame += 1;

    let (frame, patience) = (self.frame, self.max_idle_frames);

    self.trim_idle(self.max_idle_bytes);

    for entries in self.buffers.values_mut() {
      entries.retain(|entry| frame - entry.last_frame <= patience);
    }

    self.buffers.retain(|_, entries| !entries.is_empty());
  }

  /// Frees idle textures, the longest unused first, until the rest take at most `max_bytes`.
  ///
  /// Zero frees them all, for a GPU short of memory. Every texture counts as idle while they are held, so call it
  /// between frames.
  pub fn trim_idle(&mut self, max_bytes: u64) {
    let (frame, patience, is_held) = (self.frame, self.max_idle_frames, self.is_held);
    let is_idle = |entry: &PooledTexture| is_held || frame - entry.last_frame > patience;
    let mut bytes: u64 = self
      .textures
      .values()
      .flatten()
      .filter(|entry| is_idle(entry))
      .map(|entry| entry.bytes)
      .sum();

    while bytes > max_bytes {
      // A frame uses a key's textures from the first on, so the last is the longest unused.
      let Some(freed) = self
        .textures
        .values_mut()
        .filter(|entries| entries.last().is_some_and(is_idle))
        .min_by_key(|entries| entries.last().map(|entry| entry.last_frame))
        .and_then(Vec::pop)
      else {
        break;
      };

      bytes -= freed.bytes;
    }

    self.textures.retain(|_, entries| !entries.is_empty());
  }

  /// Frees everything the current frame did not reserve.
  pub(crate) fn forget_unused(&mut self) {
    let frame: u64 = self.frame;

    for entries in self.textures.values_mut() {
      entries.retain(|entry| entry.last_frame == frame);
    }

    for entries in self.buffers.values_mut() {
      entries.retain(|entry| entry.last_frame == frame);
    }

    self.textures.retain(|_, entries| !entries.is_empty());
    self.buffers.retain(|_, entries| !entries.is_empty());
  }

  /// Frees every texture and buffer, for a renderer that draws no frames.
  pub(crate) fn clear(&mut self) {
    self.textures.clear();
    self.buffers.clear();
  }

  /// Ensures `count` textures of a key exist and marks them used this frame.
  pub(crate) fn reserve_textures(&mut self, device: &wgpu::Device, key: TransientTextureKey, count: usize) {
    let frame: u64 = self.frame;
    let entries: &mut Vec<PooledTexture> = self.textures.entry(key).or_default();

    while entries.len() < count {
      let texture: wgpu::Texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("graph transient"),
        size: key.size,
        mip_level_count: key.mip_level_count,
        sample_count: key.sample_count,
        dimension: key.dimension,
        format: key.format,
        usage: key.usage,
        view_formats: &[],
        texture_binding_view_dimension: None,
      });
      let view: wgpu::TextureView = texture.create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(key.view_dimension),
        ..Default::default()
      });

      let bytes: u64 = GraphTextureDescriptor::from_texture("graph transient", &texture).get_byte_size();

      log::debug!("Transient texture made, {} KiB: {key:?}", bytes / 1024);
      entries.push(PooledTexture {
        bytes,
        texture,
        view,
        last_frame: frame,
      });
    }

    for entry in entries.iter_mut().take(count) {
      entry.last_frame = frame;
    }
  }

  /// Ensures `count` buffers of a key exist and marks them used this frame.
  pub(crate) fn reserve_buffers(&mut self, device: &wgpu::Device, key: TransientBufferKey, count: usize) {
    let frame: u64 = self.frame;
    let entries: &mut Vec<PooledBuffer> = self.buffers.entry(key).or_default();

    while entries.len() < count {
      entries.push(PooledBuffer {
        buffer: device.create_buffer(&wgpu::BufferDescriptor {
          label: Some("graph transient"),
          size: key.size,
          usage: key.usage,
          mapped_at_creation: false,
        }),
        last_frame: frame,
      });
    }

    for entry in entries.iter_mut().take(count) {
      entry.last_frame = frame;
    }
  }

  pub(crate) fn get_texture(&self, key: &TransientTextureKey, ordinal: usize) -> &PooledTexture {
    &self.textures[key][ordinal]
  }

  pub(crate) fn get_buffer(&self, key: &TransientBufferKey, ordinal: usize) -> &PooledBuffer {
    &self.buffers[key][ordinal]
  }
}
