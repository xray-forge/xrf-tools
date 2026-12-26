use std::ops::Range;

use xrf_math::glam::Vec4;
use xrf_renderer_core::{FrameGraph, GraphBindings, GraphBuffer, GraphDeclaration, StorageArrayMut};

use crate::feature::scene::statics::cull::shadow_cull::ShadowCull;
use crate::feature::scene::statics::cull::shadow_cull_dispatch::ShadowCullDispatch;
use crate::feature::scene::statics::cull::shadow_cull_group::ShadowCullGroup;
use crate::feature::scene::statics::cull::shadow_cull_handles::ShadowCullHandles;
use crate::feature::scene::statics::cull::shadow_cull_parameters::ShadowCullParameters;
use crate::feature::scene::statics::cull::shadow_cull_uniform::SHADOW_CULL_VIEWS;
use crate::feature::scene::statics::cull::static_cull_pass::StaticCullPass;
use crate::feature::scene::statics::cull::static_cull_uniform::StaticCullUniform;
use crate::feature::view::view_feature::ViewFeature;
use crate::frame::frame_encoder::FrameEncoder;
use crate::frame::static_scene_handles::StaticSceneHandles;
use crate::scene::static_scene::draw::static_cull_scratch::StaticCullScratch;

/// Shadow views a view culls the static scene for in a frame, all in one compute pass
/// (`StaticCullPass::record_shadows`): the sun's cascades and bands, the movable rows cast into them, the reflection
/// probe's faces, the top-down maps' regions and the light faces.
///
/// Each view culls into a slot, a range of its group's visible lists and of the draw arguments. A group's views share
/// one dispatch a phase, which reads a cluster once for all of them. The rules by which a shadow keeps casters are only
/// in `static/cull`'s `cs_cull_shadow_*`, and a view's kind is data (`ShadowCull`). A slot no view culls into keeps
/// what an earlier frame's cull wrote while its group's lists stand (`get_generation`).
///
/// A frame has `MOST_SLOTS` slots, claimed in the order its views are readied. A claim past them is refused
/// (`claim_slot`): its owner draws none of that work this frame and owes it the next one (`TimeSliceTurn::defer`).
///
/// The order of claims:
///
/// - the movable rows, first so that their lists keep their slots from frame to frame;
/// - the sun's cascades, nearest first, then their bands drawn ahead;
/// - the reflection probe's faces or band;
/// - the regions of the rain shadow map, the level surface and the level water;
/// - the light faces, nearest stale lights in view first.
///
/// Owners before the light faces claim at most 22 slots (four rows, six cascade draws, six probe faces, six map
/// regions), so the faces always find ten. Only a cut, which asks for every face in view at once, runs out, and the
/// rest draw the next frame.
pub(crate) struct ShadowCulls {
  groups: [ShadowCullGroup; Self::GROUPS],
  /// Bytes of a slot's visible list: the scene's visible list, aligned.
  region: u64,
  /// Slots claimed this frame, and claims refused.
  slots: u32,
  refused: u32,
  /// Draw arguments of every slot, `args_stride` bytes apart.
  args: wgpu::Buffer,
  args_stride: u64,
  /// Alignment of a slot's range in a buffer.
  alignment: u64,
}

impl ShadowCulls {
  /// Most groups in a frame, each a dispatch of the cull.
  pub(crate) const GROUPS: usize = 4;

  /// Most slots in a frame.
  pub(crate) const MOST_SLOTS: usize = Self::GROUPS * SHADOW_CULL_VIEWS;

  /// Timing name of the cull pass.
  pub(crate) const PASS: &str = "shadow cull";

  /// Names of each group's lists, on the GPU and in the graph.
  const LISTS_LABELS: [&str; Self::GROUPS] = ["shadow lists 0", "shadow lists 1", "shadow lists 2", "shadow lists 3"];

  /// Name of the draw arguments.
  const ARGS_LABEL: &str = "shadow draw arguments";

  pub(crate) fn new(device: &wgpu::Device) -> Self {
    let alignment: u64 = u64::from(device.limits().min_storage_buffer_offset_alignment);
    let args_stride: u64 = StaticCullScratch::ARGS_SIZE.next_multiple_of(alignment);

    Self {
      groups: Default::default(),
      region: 0,
      slots: 0,
      refused: 0,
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

  /// Forgets the last frame's slots and views. Each slot of this frame takes a copy of the scene's visible list,
  /// `list_bytes` long.
  pub(crate) fn begin(&mut self, list_bytes: u64) {
    self.region = list_bytes.next_multiple_of(self.alignment);
    self.slots = 0;
    self.refused = 0;

    for group in &mut self.groups {
      group.begin();
    }
  }

  /// Claims the frame's next slot, or returns `None` once `MOST_SLOTS` are claimed. No view culls into it until `cull`
  /// is called.
  ///
  /// Slots are handed out in order, so an owner that claims first each frame finds what its last cull wrote
  /// (`get_generation`).
  pub(crate) fn claim_slot(&mut self) -> Option<u32> {
    let slot: u32 = self.slots;

    if slot as usize >= Self::MOST_SLOTS {
      self.refused += 1;

      return None;
    }

    self.slots += 1;

    Some(slot)
  }

  /// Claims the next `count` slots together, for work drawn whole or not at all, or returns `None` where fewer are
  /// left.
  pub(crate) fn claim_slots(&mut self, count: u32) -> Option<Range<u32>> {
    let first: u32 = self.slots;
    let Some(end) = first.checked_add(count).filter(|end| *end as usize <= Self::MOST_SLOTS) else {
      self.refused += 1;

      return None;
    };

    self.slots = end;

    Some(first..end)
  }

  /// Counts as refused `count` views an owner left for a later frame without a claim, since the slots had run out.
  pub(crate) fn defer(&mut self, count: usize) {
    self.refused += count as u32;
  }

  /// Returns whether no claim was refused this frame, so no owner owes the next frame work.
  pub(crate) fn is_whole(&self) -> bool {
    self.refused == 0
  }

  /// Returns the number of claims refused and views left over this frame.
  pub(crate) fn get_refused(&self) -> u32 {
    self.refused
  }

  /// Culls a view with the frustum `planes` into `slot`, keeping what `kind` keeps. Its draw arguments start from
  /// `scratch`'s templates.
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

  /// Claims a slot and culls a view into it (`claim_slot`, `cull`). Returns the slot, or `None` where the frame has
  /// none left.
  pub(crate) fn add(
    &mut self,
    encoder: &mut FrameEncoder,
    scratch: &StaticCullScratch,
    planes: &[Vec4; 6],
    kind: ShadowCull,
  ) -> Option<u32> {
    let slot: u32 = self.claim_slot()?;

    self.cull(encoder, scratch, slot, planes, kind);

    Some(slot)
  }

  /// Sets whether the sun cascade's view in `slot` keeps only the trees whose shadows can fall in the camera's view.
  pub(crate) fn set_received(&mut self, slot: u32, is_received: bool) {
    let args: u32 = (self.get_args_offset(slot) / 4) as u32;

    self.groups[slot as usize / SHADOW_CULL_VIEWS].set_received(args, is_received);
  }

  /// Sizes each group's lists to the slots claimed this frame, once every owner has claimed its own.
  pub(crate) fn reserve(&mut self, device: &wgpu::Device) {
    let slots: [u32; Self::GROUPS] = std::array::from_fn(|index| self.get_group_slots(index));

    for ((group, label), slots) in self.groups.iter_mut().zip(Self::LISTS_LABELS).zip(slots) {
      if slots > 0 {
        group.reserve(device, label, self.region, slots);
      }
    }
  }

  /// Returns the generation of the lists holding `slot`, valid after this frame's `reserve`. The slot holds an earlier
  /// cull's result as long as this equals its value after that cull.
  pub(crate) fn get_generation(&self, slot: u32) -> u64 {
    self.groups[slot as usize / SHADOW_CULL_VIEWS].get_generation()
  }

  /// Returns the number of views culled this frame.
  #[cfg(test)]
  pub(crate) fn get_count(&self) -> u32 {
    self.groups.iter().map(ShadowCullGroup::get_count).sum()
  }

  /// Returns the byte offset of a slot's draw arguments.
  pub(crate) fn get_args_offset(&self, slot: u32) -> u64 {
    u64::from(slot) * self.args_stride
  }

  /// Returns every slot's draw arguments, for reading back in tests.
  #[cfg(test)]
  pub(crate) fn get_args(&self) -> &wgpu::Buffer {
    &self.args
  }

  /// Imports this frame's lists and the draw arguments into the graph.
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

  /// Declares the compute pass that culls this frame's views over `scene` into `handles`, a dispatch a group. Declares
  /// nothing when no view is culled.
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
    let culled: Vec<ShadowCullDispatch> = self
      .groups
      .iter()
      .zip(handles.lists)
      .enumerate()
      .filter(|(_, (group, _))| group.get_count() > 0)
      .filter_map(|(index, (group, lists))| {
        let lists: GraphBuffer = lists?;
        let size: u64 = self.region * u64::from(self.get_group_slots(index));

        Some(ShadowCullDispatch {
          lists: scene.get_cull_parameters(
            StorageArrayMut::new_range(lists, 0, size),
            StorageArrayMut::new(handles.args),
          ),
          views: ShadowCullParameters {
            shadow_views: runtime.push_uniform(group.get_uniform()),
          },
          has_static: group.has_static(),
        })
      })
      .collect();

    if culled.is_empty() {
      return;
    }

    culled
      .iter()
      .fold(graph.add_compute_pass(Self::PASS), |builder, group| {
        builder.parameters(&group.lists).parameters(&group.views)
      })
      .record(move |context| {
        for group in &culled {
          cull.record_shadows(context, group, params);
        }
      });
  }

  /// Returns the number of slots claimed this frame in the group at `index`.
  fn get_group_slots(&self, index: usize) -> u32 {
    self
      .slots
      .saturating_sub((index * SHADOW_CULL_VIEWS) as u32)
      .min(SHADOW_CULL_VIEWS as u32)
  }
}

impl ViewFeature for ShadowCulls {}
