use xrf_math::glam::Vec4;
use xrf_renderer_core::{FrameGraph, GraphBindings, GraphBuffer, GraphDeclaration, StorageArrayMut};

use crate::feature::scene::statics::cull::shadow_cull::ShadowCull;
use crate::feature::scene::statics::cull::shadow_cull_group::ShadowCullGroup;
use crate::feature::scene::statics::cull::shadow_cull_handles::ShadowCullHandles;
use crate::feature::scene::statics::cull::shadow_cull_parameters::ShadowCullParameters;
use crate::feature::scene::statics::cull::shadow_cull_uniform::SHADOW_CULL_VIEWS;
use crate::feature::scene::statics::cull::static_cull_parameters::StaticCullParameters;
use crate::feature::scene::statics::cull::static_cull_pass::StaticCullPass;
use crate::feature::scene::statics::cull::static_cull_uniform::StaticCullUniform;
use crate::feature::view::view_feature::ViewFeature;
use crate::frame::frame_encoder::FrameEncoder;
use crate::frame::static_scene_handles::StaticSceneHandles;
use crate::scene::static_scene::draw::static_cull_scratch::StaticCullScratch;

/// Every shadow view a view culls the static scene for in a frame, culled together in one compute pass
/// (`StaticCullPass::record_shadows`): the sun's cascades and bands, the movable rows cast into them, the reflection
/// probe's face or band, the top-down maps' regions, and the scene's light faces where the view records them. Each view
/// culls into a slot, a range of its group's visible lists and of the draw arguments; a group's views are culled in one
/// dispatch a phase, a cluster read once for all of them.
///
/// Every shadow view is culled this way, so the rules a shadow keeps casters by live once, in `static/cull`'s
/// `cs_cull_shadow_*`, and a view's kind is data (`ShadowCull`), not a variant of the shader. A slot no view culls into
/// this frame keeps what an earlier frame's cull left in it while its group's lists stand (`get_generation`).
pub(crate) struct ShadowCulls {
  groups: [ShadowCullGroup; Self::GROUPS],
  /// Bytes a slot's visible list takes: the scene's visible list, aligned.
  region: u64,
  /// Slots this frame added.
  slots: u32,
  /// Every slot's draw arguments, `args_stride` bytes apart.
  args: wgpu::Buffer,
  args_stride: u64,
  /// What a slot's range of a buffer starts at a multiple of.
  alignment: u64,
}

impl ShadowCulls {
  /// Groups a frame fills at most, each a dispatch of the cull.
  pub(crate) const GROUPS: usize = 4;

  /// Slots a frame adds at most.
  pub(crate) const MOST_SLOTS: usize = Self::GROUPS * SHADOW_CULL_VIEWS;

  /// What the cull pass is timed by.
  pub(crate) const PASS: &str = "shadow cull";

  /// What each group's lists are named by, to the GPU and in a frame's graph.
  const LISTS_LABELS: [&str; Self::GROUPS] = ["shadow lists 0", "shadow lists 1", "shadow lists 2", "shadow lists 3"];

  /// What the draw arguments are named by.
  const ARGS_LABEL: &str = "shadow draw arguments";

  pub(crate) fn new(device: &wgpu::Device) -> Self {
    let alignment: u64 = u64::from(device.limits().min_storage_buffer_offset_alignment);
    let args_stride: u64 = StaticCullScratch::ARGS_SIZE.next_multiple_of(alignment);

    Self {
      groups: Default::default(),
      region: 0,
      slots: 0,
      args: device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(Self::ARGS_LABEL),
        size: args_stride * Self::MOST_SLOTS as u64,
        usage: wgpu::BufferUsages::STORAGE
          | wgpu::BufferUsages::INDIRECT
          | wgpu::BufferUsages::COPY_DST
          | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
      }),
      args_stride,
      alignment,
    }
  }

  /// Forgets the last frame's slots and views, this frame's slots each taking a copy of the scene's visible list
  /// (`list_bytes`).
  pub(crate) fn begin(&mut self, list_bytes: u64) {
    self.region = list_bytes.next_multiple_of(self.alignment);
    self.slots = 0;

    for group in &mut self.groups {
      group.begin();
    }
  }

  /// Adds a slot no view culls into unless `cull` is asked to; answers it. The first slots of a frame keep their place
  /// from frame to frame, so an owner adding its slots first finds what its last cull left in them (`get_generation`).
  ///
  /// # Panics
  ///
  /// Past `MOST_SLOTS` slots a frame.
  pub(crate) fn add_slot(&mut self) -> u32 {
    let slot: u32 = self.slots;

    assert!(
      (slot as usize) < Self::MOST_SLOTS,
      "a view culls at most {} shadow views a frame",
      Self::MOST_SLOTS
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
    let list: u32 = ((slot as usize % SHADOW_CULL_VIEWS) as u64 * self.region / StaticCullScratch::ENTRY_BYTES) as u32;
    let args: u64 = self.get_args_offset(slot);

    self.groups[slot as usize / SHADOW_CULL_VIEWS].add_view(planes, (list, (args / 4) as u32), kind);
    scratch.reset_args_at(encoder, &self.args, args);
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

    self.groups[slot as usize / SHADOW_CULL_VIEWS].set_received(args, is_received);
  }

  /// Makes each group's lists hold the slots added this frame, once every owner added its own.
  pub(crate) fn reserve(&mut self, device: &wgpu::Device) {
    let slots: [u32; Self::GROUPS] = std::array::from_fn(|index| self.get_group_slots(index));

    for ((group, label), slots) in self.groups.iter_mut().zip(Self::LISTS_LABELS).zip(slots) {
      if slots > 0 {
        group.reserve(device, label, self.region, slots);
      }
    }
  }

  /// Which lists `slot` lies in, once this frame's were reserved: it holds what an earlier cull into it left while this
  /// answers what it did after that cull, whatever frames passed between.
  pub(crate) fn get_generation(&self, slot: u32) -> u64 {
    self.groups[slot as usize / SHADOW_CULL_VIEWS].get_generation()
  }

  /// Views culled this frame, which a test reads the slots of back.
  #[cfg(test)]
  pub(crate) fn get_count(&self) -> u32 {
    self.groups.iter().map(ShadowCullGroup::get_count).sum()
  }

  /// Where a slot's draw arguments start in the draw arguments.
  pub(crate) fn get_args_offset(&self, slot: u32) -> u64 {
    u64::from(slot) * self.args_stride
  }

  /// Every slot's draw arguments, which a test reads back.
  #[cfg(test)]
  pub(crate) fn get_args(&self) -> &wgpu::Buffer {
    &self.args
  }

  /// Imports the lists this frame reserved and the draw arguments into the graph: what the cull pass writes and the
  /// slots' draws read.
  pub(crate) fn import<'a>(
    &'a self,
    graph: &mut FrameGraph<'a>,
    bindings: &mut GraphBindings<'a>,
  ) -> ShadowCullHandles {
    let mut lists: [Option<GraphBuffer>; Self::GROUPS] = [None; Self::GROUPS];

    for ((handle, group), label) in lists.iter_mut().zip(&self.groups).zip(Self::LISTS_LABELS) {
      *handle = group
        .get_lists()
        .map(|buffer| bindings.import_buffer(&mut *graph, label, buffer));
    }

    ShadowCullHandles {
      lists,
      args: bindings.import_buffer(&mut *graph, Self::ARGS_LABEL, &self.args),
      region: self.region,
      args_stride: self.args_stride,
    }
  }

  /// Declares the cull of every view culled this frame over `scene` as one compute pass where any is, a dispatch a
  /// group, by the static `cull` and its uniform, into the lists and arguments `handles` imported.
  pub(crate) fn add_cull_pass<'a>(
    &'a self,
    GraphDeclaration {
      graph,
      bindings: _,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    scene: &StaticSceneHandles,
    handles: ShadowCullHandles,
    (cull, params): (&'a StaticCullPass, &'a StaticCullUniform),
  ) {
    let culled: Vec<(StaticCullParameters, ShadowCullParameters, bool)> = self
      .groups
      .iter()
      .zip(handles.lists)
      .enumerate()
      .filter(|(_, (group, _))| group.get_count() > 0)
      .filter_map(|(index, (group, lists))| {
        let lists: GraphBuffer = lists?;
        let size: u64 = self.region * u64::from(self.get_group_slots(index));

        Some((
          scene.get_cull_parameters(
            StorageArrayMut::new_range(lists, 0, size),
            StorageArrayMut::new(handles.args),
          ),
          ShadowCullParameters {
            shadow_views: runtime.push_uniform(group.get_uniform()),
          },
          group.has_static(),
        ))
      })
      .collect();

    if culled.is_empty() {
      return;
    }

    culled
      .iter()
      .fold(graph.add_compute_pass(Self::PASS), |builder, (parameters, views, _)| {
        builder.parameters(parameters).parameters(views)
      })
      .record(move |context| {
        for (parameters, views, has_static) in &culled {
          cull.record_shadows(context, parameters, views, params, *has_static);
        }
      });
  }

  /// Slots of the group at `index` this frame added.
  fn get_group_slots(&self, index: usize) -> u32 {
    self
      .slots
      .saturating_sub((index * SHADOW_CULL_VIEWS) as u32)
      .min(SHADOW_CULL_VIEWS as u32)
  }
}

impl ViewFeature for ShadowCulls {
  fn release(&mut self) {
    for group in &mut self.groups {
      group.release();
    }
  }
}
