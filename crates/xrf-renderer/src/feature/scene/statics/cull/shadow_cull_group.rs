use xrf_math::glam::{UVec4, Vec4};

use crate::feature::scene::statics::cull::shadow_cull::ShadowCull;
use crate::feature::scene::statics::cull::shadow_cull_uniform::{SHADOW_CULL_VIEWS, ShadowCullUniform};

/// Up to `SHADOW_CULL_VIEWS` slots of a view's shadow culls, culled in one dispatch a phase: their visible lists, one
/// buffer `region` bytes a slot, as large as one storage binding holds, and what the cull is told of each view culled
/// into them this frame.
pub(crate) struct ShadowCullGroup {
  /// Its slots' visible lists: made by the first `reserve` that adds a slot to it, grown by doubling, and let go of by
  /// `release`.
  lists: Option<wgpu::Buffer>,
  /// The `region` the lists were last laid out by, none while they hold nothing.
  laid_out: Option<u64>,
  /// How many times the lists were made or laid out anew, each leaving nothing an earlier cull put in them.
  generation: u64,
  uniform: ShadowCullUniform,
}

impl ShadowCullGroup {
  /// Bytes the lists are made at least, so a group whose views take few grows them seldom.
  const LISTS_LEAST: u64 = 64 * 1024;

  /// Forgets the last frame's views.
  pub(crate) fn begin(&mut self) {
    self.uniform.count.x = 0;
  }

  /// Takes a view culled by the frustum `planes` into the slot whose list starts at entry `list` and whose draw
  /// arguments start at word `args`, keeping what `kind` keeps.
  pub(crate) fn add_view(&mut self, planes: &[Vec4; 6], (list, args): (u32, u32), kind: ShadowCull) {
    let view: usize = self.get_count() as usize;

    self.uniform.planes[view * 6..view * 6 + 6].copy_from_slice(planes);
    self.uniform.ranges[view] = UVec4::new(list, args, kind.get_flags(), 0);
    self.uniform.count.x += 1;
  }

  /// Has the view whose draw arguments start at word `args` keep only the trees whose shadows can fall in the camera's
  /// view, or every tree; nothing where no view of this frame starts there.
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

  /// Makes the lists hold `slots` slots `region` bytes apart, doubling them where they are too small, never past
  /// `SHADOW_CULL_VIEWS` slots; `label` names them to the GPU.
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

  /// Lets go of the lists, made again by the next `reserve` that adds a slot to the group.
  pub(crate) fn release(&mut self) {
    self.lists = None;
    self.laid_out = None;
  }

  /// Views culled into it this frame.
  pub(crate) fn get_count(&self) -> u32 {
    self.uniform.count.x
  }

  /// What the cull is told of its views this frame.
  pub(crate) fn get_uniform(&self) -> &ShadowCullUniform {
    &self.uniform
  }

  /// Whether any view of this frame keeps what is static, which the single draws all are.
  pub(crate) fn has_static(&self) -> bool {
    self.uniform.ranges[..self.get_count() as usize]
      .iter()
      .any(|range| range.z & ShadowCull::MOVABLE == 0)
  }

  /// Which lists `reserve` last left: while it answers the same, a slot no view culls into keeps what an earlier cull
  /// left in it.
  pub(crate) fn get_generation(&self) -> u64 {
    self.generation
  }

  /// Its lists, where a `reserve` made them.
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
