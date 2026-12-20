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

/// Every shadow view a view culls the static scene for in a frame, culled together in one compute pass
/// (`StaticCullPass::record_shadows`): the sun's cascades and bands, the movable rows cast into them, the reflection
/// probe's face or band, the top-down maps' regions, and the scene's light faces where the view records them. Each view
/// culls into a slot, a range of its group's visible lists and of the draw arguments; a group's views are culled in one
/// dispatch a phase, a cluster read once for all of them.
///
/// Every shadow view is culled this way, so the rules a shadow keeps casters by live once, in `static/cull`'s
/// `cs_cull_shadow_*`, and a view's kind is data (`ShadowCull`), not a variant of the shader. A slot no view culls into
/// this frame keeps what an earlier frame's cull left in it while its group's lists stand (`get_generation`).
///
/// A frame's slots are a budget of `MOST_SLOTS`, claimed in the order the frame readies its views, and a claim past it
/// is refused (`claim_slot`): its owner draws none of that work this frame and owes it at once the next
/// (`TimeSliceTurn::defer`). The order: the movable rows first, so their lists keep their slots from frame to frame;
/// the sun's cascades, the nearest first, then their bands drawn ahead; the reflection probe's faces or band; the rain
/// shadow map's, the level surface's and the level water's regions; last the scene's light faces, the nearest stale
/// lights in view first. Each owner before the faces claims a bounded few (four rows, six cascade draws, six probe
/// faces, six map regions), so the faces always find ten slots, and only a cut's, which ask for every face in view at
/// once, meet the end: the rest of them draw the next frame.
pub(crate) struct ShadowCulls {
  groups: [ShadowCullGroup; Self::GROUPS],
  /// Bytes a slot's visible list takes: the scene's visible list, aligned.
  region: u64,
  /// Slots this frame added, and claims it refused.
  slots: u32,
  refused: u32,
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

  /// Forgets the last frame's slots and views, this frame's slots each taking a copy of the scene's visible list
  /// (`list_bytes`).
  pub(crate) fn begin(&mut self, list_bytes: u64) {
    self.region = list_bytes.next_multiple_of(self.alignment);
    self.slots = 0;
    self.refused = 0;

    for group in &mut self.groups {
      group.begin();
    }
  }

  /// Claims the frame's next slot, which no view culls into unless `cull` is asked to; none once the frame's
  /// `MOST_SLOTS` are claimed. The first slots of a frame keep their place from frame to frame, so an owner claiming
  /// its slots first finds what its last cull left in them (`get_generation`).
  pub(crate) fn claim_slot(&mut self) -> Option<u32> {
    let slot: u32 = self.slots;

    if slot as usize >= Self::MOST_SLOTS {
      self.refused += 1;

      return None;
    }

    self.slots += 1;

    Some(slot)
  }

  /// Claims the frame's next `count` slots together, for work drawn whole from several or not at all; none where fewer
  /// are left.
  pub(crate) fn claim_slots(&mut self, count: u32) -> Option<Range<u32>> {
    let first: u32 = self.slots;
    let Some(end) = first.checked_add(count).filter(|end| *end as usize <= Self::MOST_SLOTS) else {
      self.refused += 1;

      return None;
    };

    self.slots = end;

    Some(first..end)
  }

  /// Notes `count` views an owner left for a later frame without a claim, the frame's slots spent before it could ask,
  /// so the frame is not whole while they wait.
  pub(crate) fn defer(&mut self, count: usize) {
    self.refused += count as u32;
  }

  /// Whether the frame claimed every slot asked for, so no owner owes the next frame work it could not draw.
  pub(crate) fn is_whole(&self) -> bool {
    self.refused == 0
  }

  /// Claims the frame refused, and views left without one, which the next frames draw.
  pub(crate) fn get_refused(&self) -> u32 {
    self.refused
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

  /// Claims a slot and culls a view by the frustum `planes` into it (`claim_slot`, `cull`); answers the slot, none
  /// where the frame has none left.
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

  /// Slots of the group at `index` this frame added.
  fn get_group_slots(&self, index: usize) -> u32 {
    self
      .slots
      .saturating_sub((index * SHADOW_CULL_VIEWS) as u32)
      .min(SHADOW_CULL_VIEWS as u32)
  }
}

impl ViewFeature for ShadowCulls {}
