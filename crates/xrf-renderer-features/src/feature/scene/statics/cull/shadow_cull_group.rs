use xrf_math::glam::{UVec4, Vec4};

use crate::feature::scene::statics::cull::shadow_cull::ShadowCull;
use crate::feature::scene::statics::cull::shadow_cull_uniform::{SHADOW_CULL_VIEWS, ShadowCullUniform};

/// Up to `SHADOW_CULL_VIEWS` slots of a view's shadow culls, culled in one dispatch a phase. Their visible lists share
/// one buffer, `region` bytes a slot, within one storage binding.
pub(crate) struct ShadowCullGroup {
  /// Visible lists of its slots, made by the first `reserve` with a slot and grown by doubling.
  lists: Option<wgpu::Buffer>,
  /// Region size the lists were last laid out by, `None` while they hold nothing.
  laid_out: Option<u64>,
  /// Number of times the lists were made or laid out anew, each of which loses what earlier culls wrote.
  generation: u64,
  uniform: ShadowCullUniform,
}

impl ShadowCullGroup {
  /// Least size of the lists in bytes, so a group with few entries seldom grows.
  const LISTS_LEAST: u64 = 64 * 1024;

  /// Forgets the last frame's views.
  pub(crate) fn begin(&mut self) {
    self.uniform.count.x = 0;
  }

  /// Adds a view with the frustum `planes` that keeps what `kind` keeps. Its slot's list starts at entry `list` and its
  /// draw arguments at word `args`.
  pub(crate) fn add_view(&mut self, planes: &[Vec4; 6], (list, args): (u32, u32), kind: ShadowCull) {
    let view: usize = self.get_count() as usize;

    self.uniform.planes[view * 6..view * 6 + 6].copy_from_slice(planes);
    self.uniform.ranges[view] = UVec4::new(list, args, kind.get_flags(), 0);
    self.uniform.count.x += 1;
  }

  /// Sets whether the view whose draw arguments start at word `args` keeps only the trees whose shadows can fall in the
  /// camera's view. Does nothing when no view of this frame starts there.
  pub(crate) fn set_received(&mut self, args: u32, is_received: bool) {
    let count: usize = self.get_count() as usize;
    let Some(range) = self.uniform.ranges[..count].iter_mut().find(|range| range.y == args) else {
      return;
    };

    range.z = if is_received {
      range.z | ShadowCull::RECEIVED
    } else {
      range.z & !ShadowCull::RECEIVED
    };
  }

  /// Grows the lists to `slots` slots of `region` bytes by doubling, up to `SHADOW_CULL_VIEWS` slots, under the GPU
  /// label `label`.
  pub(crate) fn reserve(&mut self, device: &wgpu::Device, label: &'static str, region: u64, slots: u32) {
    let most: u64 = region * SHADOW_CULL_VIEWS as u64;
    let size: u64 = (region * u64::from(slots)).max(Self::LISTS_LEAST);
    let held: u64 = self.lists.as_ref().map_or(0, wgpu::Buffer::size);

    if size <= held && self.laid_out == Some(region) {
      return;
    }

    self.laid_out = Some(region);
    self.generation += 1;

    if size <= held {
      return;
    }

    self.lists = Some(
      device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: size
          .max((held * 2).min(most))
          .next_multiple_of(wgpu::COPY_BUFFER_ALIGNMENT * 64),
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
      }),
    );
  }

  /// Returns the number of views culled this frame.
  pub(crate) fn get_count(&self) -> u32 {
    self.uniform.count.x
  }

  /// Returns the cull's uniform for this frame's views.
  pub(crate) fn get_uniform(&self) -> &ShadowCullUniform {
    &self.uniform
  }

  /// Returns whether any view of this frame keeps static rows, which all single draws are.
  pub(crate) fn has_static(&self) -> bool {
    self.uniform.ranges[..self.get_count() as usize]
      .iter()
      .any(|range| range.z & ShadowCull::MOVABLE == 0)
  }

  /// Returns the generation of the lists. While it stays the same, a slot no view culls into keeps what an earlier cull
  /// wrote.
  pub(crate) fn get_generation(&self) -> u64 {
    self.generation
  }

  /// Returns the lists, or `None` before a `reserve` made them.
  pub(crate) fn get_lists(&self) -> Option<&wgpu::Buffer> {
    self.lists.as_ref()
  }
}

impl Default for ShadowCullGroup {
  fn default() -> Self {
    Self {
      lists: None,
      laid_out: None,
      generation: 0,
      uniform: bytemuck::Zeroable::zeroed(),
    }
  }
}
