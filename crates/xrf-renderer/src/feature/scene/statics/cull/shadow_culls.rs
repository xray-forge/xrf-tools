use xrf_math::glam::{UVec4, Vec4};
use xrf_renderer_core::{GraphBuffer, GraphDeclaration, StorageArray, StorageArrayMut};

use crate::feature::scene::statics::cull::shadow_cull::ShadowCull;
use crate::feature::scene::statics::cull::shadow_cull_handles::ShadowCullHandles;
use crate::feature::scene::statics::cull::shadow_cull_parameters::ShadowCullParameters;
use crate::feature::scene::statics::cull::shadow_cull_uniform::{SHADOW_CULL_VIEWS, ShadowCullUniform};
use crate::feature::scene::statics::cull::static_cull_parameters::StaticCullParameters;
use crate::feature::scene::statics::cull::static_cull_pass::StaticCullPass;
use crate::feature::scene::statics::cull::static_cull_uniform::StaticCullUniform;
use crate::feature::scene::statics::draw::static_draw_parameters::StaticDrawParameters;
use crate::frame::frame_encoder::FrameEncoder;
use crate::frame::static_scene_handles::StaticSceneHandles;
use crate::scene::static_scene::draw::static_cull_scratch::StaticCullScratch;
use crate::scene::static_scene::geometry::vertex::static_layout::StaticLayout;

/// The shadow views an owner culls in a frame, culled together in one dispatch a phase
/// (`StaticCullPass::record_shadows`): every slot's visible list and draw arguments a range of one buffer each, and
/// what the cull is told of each view culled into a slot this frame.
///
/// Every shadow view is culled this way, a cluster read once for all of an owner's views, so the rules a shadow keeps
/// casters by live once, in `static/cull`'s `cs_cull_shadow_*`, and a view's kind is data (`ShadowCull`), not a
/// variant of the shader. A slot no view culls into this frame keeps what an earlier frame's cull left in it.
pub(crate) struct ShadowCulls {
  /// What the lists and the draw arguments are named by, to the GPU and in a frame's graph.
  labels: [&'static str; 2],
  /// Every slot's visible list, `region` bytes apart: made by the first `reserve`, as large as the slots take, and let
  /// go of by `release` while the owner rests.
  lists: Option<wgpu::Buffer>,
  region: u64,
  /// The `region` the lists were last laid out by, none while they hold nothing.
  laid_out: Option<u64>,
  /// Slots this frame added.
  slots: u32,
  /// Every slot's draw arguments, `args_stride` bytes apart.
  args: wgpu::Buffer,
  args_stride: u64,
  /// What a slot's range of a buffer starts at a multiple of.
  alignment: u64,
  uniform: ShadowCullUniform,
}

impl ShadowCulls {
  /// Bytes the lists are made at least, so an owner whose views take few grows them seldom.
  const LISTS_LEAST: u64 = 64 * 1024;

  /// Culls for views whose lists and draw arguments are named by `labels`.
  pub(crate) fn new(device: &wgpu::Device, labels: [&'static str; 2]) -> Self {
    let alignment: u64 = u64::from(device.limits().min_storage_buffer_offset_alignment);
    let args_stride: u64 = StaticCullScratch::ARGS_SIZE.next_multiple_of(alignment);

    Self {
      labels,
      lists: None,
      region: 0,
      laid_out: None,
      slots: 0,
      args: device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(labels[1]),
        size: args_stride * SHADOW_CULL_VIEWS as u64,
        usage: wgpu::BufferUsages::STORAGE
          | wgpu::BufferUsages::INDIRECT
          | wgpu::BufferUsages::COPY_DST
          | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
      }),
      args_stride,
      alignment,
      uniform: bytemuck::Zeroable::zeroed(),
    }
  }

  /// Forgets the last frame's slots and views, this frame's slots each taking a copy of the scene's visible list
  /// (`list_bytes`).
  pub(crate) fn begin(&mut self, list_bytes: u64) {
    self.region = list_bytes.next_multiple_of(self.alignment);
    self.slots = 0;
    self.uniform.count = UVec4::ZERO;
  }

  /// Adds a slot no view culls into unless `cull` is asked to, keeping what the last frame's cull of the same slot left
  /// in it while `reserve` lays the lists out as they were; answers it.
  ///
  /// # Panics
  ///
  /// Past `SHADOW_CULL_VIEWS` slots a frame: one binding of the lists holds no more.
  pub(crate) fn add_slot(&mut self) -> u32 {
    let slot: u32 = self.slots;

    assert!(
      (slot as usize) < SHADOW_CULL_VIEWS,
      "a shadow cull takes at most {SHADOW_CULL_VIEWS} views"
    );
    self.slots += 1;

    slot
  }

  /// Culls a view by the frustum `planes` into `slot`, keeping what `kind` keeps, its draw arguments started from those
  /// every cull starts with (`scratch`).
  pub(crate) fn cull(
    &mut self,
    encoder: &mut FrameEncoder,
    scratch: &StaticCullScratch,
    slot: u32,
    planes: &[Vec4; 6],
    kind: ShadowCull,
  ) {
    let view: usize = self.uniform.count.x as usize;

    self.uniform.planes[view * 6..view * 6 + 6].copy_from_slice(planes);
    self.uniform.ranges[view] = UVec4::new(
      (self.get_list_offset(slot) / StaticCullScratch::ENTRY_BYTES) as u32,
      (self.get_args_offset(slot) / 4) as u32,
      kind.get_flags(),
      0,
    );
    self.uniform.count.x += 1;
    scratch.reset_args_at(encoder, &self.args, self.get_args_offset(slot));
  }

  /// Adds a slot and culls a view by the frustum `planes` into it (`add_slot`, `cull`); answers the slot.
  pub(crate) fn add(
    &mut self,
    encoder: &mut FrameEncoder,
    scratch: &StaticCullScratch,
    planes: &[Vec4; 6],
    kind: ShadowCull,
  ) -> u32 {
    let slot: u32 = self.add_slot();

    self.cull(encoder, scratch, slot, planes, kind);

    slot
  }

  /// Has the sun cascade's view culled into `slot` keep only the trees whose shadows can fall in the camera's view, or
  /// every tree.
  pub(crate) fn set_received(&mut self, slot: u32, is_received: bool) {
    let args: u32 = (self.get_args_offset(slot) / 4) as u32;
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

  /// Makes the lists hold every slot added this frame, doubling them where they are too small. Answers whether they
  /// were made or laid out anew, so no slot keeps what an earlier frame's cull left in it.
  pub(crate) fn reserve(&mut self, device: &wgpu::Device) -> bool {
    let size: u64 = self.get_lists_size().max(Self::LISTS_LEAST);
    let held: u64 = self.lists.as_ref().map_or(0, wgpu::Buffer::size);
    let is_laid_out: bool = self.laid_out == Some(self.region);

    self.laid_out = Some(self.region);

    if size <= held {
      return !is_laid_out;
    }

    self.lists = Some(device.create_buffer(&wgpu::BufferDescriptor {
      label: Some(self.labels[0]),
      size: size.max(held * 2).next_multiple_of(wgpu::COPY_BUFFER_ALIGNMENT * 64),
      usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC,
      mapped_at_creation: false,
    }));

    true
  }

  /// Lets go of the lists while the owner culls nothing, made again by the next `reserve`.
  pub(crate) fn release(&mut self) {
    self.lists = None;
    self.laid_out = None;
  }

  /// Views culled this frame.
  pub(crate) fn get_count(&self) -> u32 {
    self.uniform.count.x
  }

  /// Whether any view keeps what is static, which the single draws all are.
  pub(crate) fn has_static(&self) -> bool {
    self.uniform.ranges[..self.get_count() as usize]
      .iter()
      .any(|range| range.z & ShadowCull::MOVABLE == 0)
  }

  /// The lists this frame's `reserve` made hold its slots.
  ///
  /// # Panics
  ///
  /// When nothing reserved them since they were made or last released.
  pub(crate) fn get_lists(&self) -> &wgpu::Buffer {
    self
      .lists
      .as_ref()
      .expect("a shadow cull's lists are reserved before its views are culled")
  }

  /// Every slot's draw arguments, which a test reads back.
  #[cfg(test)]
  pub(crate) fn get_args(&self) -> &wgpu::Buffer {
    &self.args
  }

  /// Where a slot's draw arguments start in `get_args`.
  pub(crate) fn get_args_offset(&self, slot: u32) -> u64 {
    u64::from(slot) * self.args_stride
  }

  /// Imports the lists and draw arguments into the graph, and declares the cull of every view culled this frame over
  /// `scene` as one compute pass `name` where any is, by the static `cull` and its uniform: answers what the slots'
  /// draws read.
  pub(crate) fn add_cull_pass<'a>(
    &'a self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    scene: &StaticSceneHandles,
    (cull, params): (&'a StaticCullPass, &'a StaticCullUniform),
    name: &'static str,
  ) -> ShadowCullHandles {
    let [lists_label, args_label] = self.labels;
    let lists: GraphBuffer = bindings.import_buffer(&mut *graph, lists_label, self.get_lists());
    let args: GraphBuffer = bindings.import_buffer(&mut *graph, args_label, &self.args);

    if self.get_count() > 0 {
      let parameters: StaticCullParameters = scene.get_cull_parameters(
        StorageArrayMut::new_range(lists, 0, self.get_lists_size()),
        StorageArrayMut::new(args),
      );
      let views: ShadowCullParameters = ShadowCullParameters {
        shadow_views: runtime.push_uniform(&self.uniform),
      };

      graph
        .add_compute_pass(name)
        .parameters(&parameters)
        .parameters(&views)
        .record(move |context| cull.record_shadows(context, &parameters, &views, params, self));
    }

    ShadowCullHandles { lists, args }
  }

  /// Each layout's draws of a slot's range of the lists, as the graph imported them (`add_cull_pass`).
  pub(crate) fn get_layout_draws(
    &self,
    scene: &StaticSceneHandles,
    handles: ShadowCullHandles,
    slot: u32,
  ) -> [StaticDrawParameters; StaticLayout::COUNT] {
    scene.get_layout_draws(StorageArray::new_range(
      handles.lists,
      self.get_list_offset(slot),
      self.region,
    ))
  }

  /// Bytes of the lists this frame's slots take.
  fn get_lists_size(&self) -> u64 {
    self.region * u64::from(self.slots)
  }

  fn get_list_offset(&self, slot: u32) -> u64 {
    u64::from(slot) * self.region
  }
}
