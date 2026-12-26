use crate::scene::static_scene::draw::static_cull_scratch::StaticCullScratch;

/// Buffers a view's camera cull writes and its draws read.
///
/// Each view has its own, so the views of one scene cull and draw in any order. The scene keeps what every cull starts
/// from (`StaticCullScratch`).
pub(crate) struct StaticViewCull {
  pub lists: wgpu::Buffer,
  /// Clusters the early phase set aside for the late one, with as many entries as the visible list.
  pub candidates: wgpu::Buffer,
  pub args: wgpu::Buffer,
  /// Late draw arguments of each batch, then the late phase's dispatch and the number of candidates.
  pub late: wgpu::Buffer,
  /// Late phase's dispatch, copied out of `late` since a dispatch cannot read a buffer it also binds.
  pub late_dispatch: wgpu::Buffer,
}

impl StaticViewCull {
  /// Creates buffers whose lists hold `list_bytes` (`StaticCullScratch::get_list_bytes`).
  pub(crate) fn new(device: &wgpu::Device, list_bytes: u64) -> Self {
    let drawn: wgpu::BufferUsages = wgpu::BufferUsages::STORAGE
      | wgpu::BufferUsages::INDIRECT
      | wgpu::BufferUsages::COPY_DST
      | wgpu::BufferUsages::COPY_SRC;
    let buffer = |label: &str, size: u64, usage: wgpu::BufferUsages| {
      device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size,
        usage,
        mapped_at_creation: false,
      })
    };
    let [lists, candidates] = ["static lists", "static candidates"]
      .map(|label| buffer(label, Self::get_list_size(list_bytes), wgpu::BufferUsages::STORAGE));

    Self {
      lists,
      candidates,
      args: buffer("static draw arguments", StaticCullScratch::ARGS_SIZE, drawn),
      late: buffer("static late draw arguments", StaticCullScratch::LATE_SIZE, drawn),
      late_dispatch: buffer(
        "static late dispatch",
        12,
        wgpu::BufferUsages::INDIRECT | wgpu::BufferUsages::COPY_DST,
      ),
    }
  }

  /// Grows `held` to lists of at least `list_bytes`, at least doubling them. The contents are lost, since every cull
  /// fills them whole.
  pub(crate) fn fit(held: &mut Option<Self>, device: &wgpu::Device, list_bytes: u64) {
    match held {
      Some(cull) if cull.lists.size() >= list_bytes => {}
      _ => {
        let doubled: u64 = held.as_ref().map_or(0, |cull| cull.lists.size() * 2);

        *held = Some(Self::new(device, list_bytes.max(doubled)));
      }
    }
  }

  /// Returns the size to make lists of `list_bytes` at, aligned so a growing level seldom remakes them.
  fn get_list_size(list_bytes: u64) -> u64 {
    list_bytes.max(1).next_multiple_of(wgpu::COPY_BUFFER_ALIGNMENT * 64)
  }
}
