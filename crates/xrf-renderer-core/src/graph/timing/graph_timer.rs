use crate::graph::graph_owner::GraphOwner;
use crate::graph::timing::gpu_zones::GpuZones;
use crate::graph::timing::graph_pass_time::GraphPassTime;
use crate::graph::timing::graph_tagged_time::GraphTaggedTime;
use crate::graph::timing::group_stamps::GroupStamps;
use crate::graph::timing::pass_span::PassSpan;
use crate::graph::timing::stamp_place::StampPlace;
use crate::graph::timing::timed_pass::TimedPass;
use crate::graph::timing::timer_slot::TimerSlot;

/// What each pass of the graph's frames cost on the GPU, with no code in any pass: the graph writes timestamps between
/// its passes where the device can, and at each render and compute pass's own ends where it cannot (`StampPlace`), each
/// encode group into a range of the query set of its own so the groups still record at once, and the stamps are read
/// back without waiting, a few frames in flight at once. A device writing no timestamps times nothing.
pub struct GraphTimer {
  place: Option<StampPlace>,
  /// None where the device writes no timestamps.
  slots: Vec<TimerSlot>,
  /// Stamps a frame can write.
  capacity: u32,
  /// Nanoseconds a timestamp tick lasts.
  period: f32,
  is_enabled: bool,
  /// The slot this frame records into, while a frame is timed.
  frame: Option<usize>,
  /// Milliseconds summed per owner's pass since that owner's last `take`, in the order passes were first seen.
  sums: Vec<(TimedPass, f64)>,
  /// Frames read back per owner since its last `take`, which its passes' sums are averaged over.
  frames: Vec<(GraphOwner, u32)>,
  /// The tag the frame timed next carries.
  tag: u64,
  /// Each pass of each frame read back since the last `take_tagged`, under its frame's tag, the latest `TAGGED_MOST`.
  tagged: Vec<GraphTaggedTime>,
  zones: GpuZones,
}

impl GraphTimer {
  /// Stamps a frame can write before the timer first grows.
  pub const CAPACITY: u32 = 256;
  /// Frames of stamps on their way back at once.
  pub const SLOTS: usize = 3;
  /// Passes' times kept for `take_tagged` at most, the oldest let go past it.
  pub const TAGGED_MOST: usize = 4096;

  pub fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
    let place: Option<StampPlace> = StampPlace::of(device.features());

    Self {
      place,
      slots: place.map_or_else(Vec::new, |_| Self::create_slots(device, Self::CAPACITY)),
      capacity: Self::CAPACITY,
      period: queue.get_timestamp_period(),
      is_enabled: false,
      frame: None,
      sums: Vec::new(),
      frames: Vec::new(),
      tag: 0,
      tagged: Vec::new(),
      zones: GpuZones::default(),
    }
  }

  /// Whether frames are timed: asked for, and the device writes timestamps.
  pub fn is_timing(&self) -> bool {
    self.is_enabled && self.place.is_some()
  }

  /// Turns the timing on or off, a change dropping every sum gathered so far.
  pub fn set_enabled(&mut self, is_enabled: bool) {
    if self.is_enabled != is_enabled {
      self.is_enabled = is_enabled;
      self.sums.clear();
      self.frames.clear();
      self.tagged.clear();
    }
  }

  /// Tags the frames timed from now on, which `take_tagged` answers their passes' times under.
  pub fn set_tag(&mut self, tag: u64) {
    self.tag = tag;
  }

  /// Every pass of every frame read back since the last call, each under the tag its frame was timed with, in the order
  /// they were read back.
  pub fn take_tagged(&mut self) -> Vec<GraphTaggedTime> {
    self.collect();

    std::mem::take(&mut self.tagged)
  }

  /// Moves the stamps of the frames submitted so far on their way back; call after each submit.
  pub fn request(&self, device: &wgpu::Device, queue: &wgpu::Queue) {
    if let Some(place) = self.place {
      for slot in &self.slots {
        slot.advance(device, queue, place);
      }
    }
  }

  /// Each of an owner's passes' mean GPU milliseconds a frame over the frames read back since that owner's last call,
  /// which starts its next span: a pass a frame did not run, as a cascade redrawn only when due, counts nought there,
  /// so the passes add up to the frame. `GraphOwner::Frame` for passes no owner was named for.
  pub fn take(&mut self, owner: GraphOwner) -> Vec<GraphPassTime> {
    self.collect();

    let (taken, kept): (Vec<_>, Vec<_>) = std::mem::take(&mut self.sums)
      .into_iter()
      .partition(|(it, _)| it.owner == owner);
    let frames: u32 = self
      .frames
      .iter()
      .find(|(it, _)| *it == owner)
      .map_or(0, |(_, frames)| *frames);

    self.sums = kept;
    self.frames.retain(|(it, _)| *it != owner);

    taken
      .into_iter()
      .map(|(pass, total)| GraphPassTime {
        name: pass.to_name(),
        gpu_time: (total / f64::from(frames.max(1))) as f32,
      })
      .collect()
  }

  /// Starts timing a frame of encode groups of `passes` passes each, unless timing is off or every slot is still on its
  /// way back: answers each group's stamps. A frame past the capacity grows the timer once every slot is back, and goes
  /// untimed until then.
  pub(crate) fn begin_frame(&mut self, device: &wgpu::Device, passes: &[u32]) -> Option<Vec<GroupStamps>> {
    self.collect();
    self.frame = None;

    let place: StampPlace = self.place.filter(|_| self.is_enabled && !passes.is_empty())?;
    let total: u32 = passes.iter().map(|passes| place.count_stamps(*passes)).sum();

    if total > self.capacity {
      if !self.slots.iter().all(|slot| slot.is_at(TimerSlot::IDLE)) {
        return None;
      }

      self.capacity = total.next_power_of_two();
      self.slots = Self::create_slots(device, self.capacity);
    }

    let index: usize = self.slots.iter().position(|slot| slot.is_at(TimerSlot::IDLE))?;
    let slot: &mut TimerSlot = &mut self.slots[index];
    let mut first: u32 = 0;

    slot.resolve.count = total;
    self.frame = Some(index);

    Some(
      passes
        .iter()
        .enumerate()
        .map(|(group, count)| {
          let is_last: bool = group == passes.len() - 1;
          let resolve = (is_last && place == StampPlace::BetweenPasses).then(|| slot.resolve.clone());
          let stamps: GroupStamps = GroupStamps::new(place, slot.resolve.queries.clone(), first, resolve);

          first += place.count_stamps(*count);

          stamps
        })
        .collect(),
    )
  }

  /// Takes what a recorded frame's groups stamped into its slot, asked for once the frame is submitted.
  pub(crate) fn finish_frame(&mut self, groups: Vec<GroupStamps>) {
    if let Some(index) = self.frame.take() {
      let slot: &mut TimerSlot = &mut self.slots[index];

      slot.passes = groups.into_iter().flat_map(|group| group.passes).collect();
      slot.tag = self.tag;
      slot.set_state(TimerSlot::RECORDED);
    }
  }

  fn create_slots(device: &wgpu::Device, capacity: u32) -> Vec<TimerSlot> {
    (0..Self::SLOTS).map(|_| TimerSlot::new(device, capacity)).collect()
  }

  /// Adds every frame read back to the sums, freeing its slot.
  fn collect(&mut self) {
    let to_milliseconds: f64 = f64::from(self.period) / 1_000_000.0;

    for slot in &mut self.slots {
      if !slot.is_at(TimerSlot::MAPPED) {
        continue;
      }

      if let Ok(view) = slot.resolve.read.slice(..).get_mapped_range() {
        let stamps: Vec<u64> = view[..slot.resolve.count as usize * size_of::<u64>()]
          .as_chunks::<8>()
          .0
          .iter()
          .map(|bytes| u64::from_le_bytes(*bytes))
          .collect();
        let spans: Vec<PassSpan<'_>> = PassSpan::list(&slot.passes, &stamps);

        self.zones.send(&spans, self.period);

        let mut owners: Vec<GraphOwner> = Vec::new();

        for PassSpan { pass, begin, end } in spans {
          let spent: f64 = (end - begin) as f64 * to_milliseconds;

          match self
            .sums
            .iter_mut()
            .find(|(it, _)| it.owner == pass.owner && it.passes == pass.passes)
          {
            Some((_, total)) => *total += spent,
            None => self.sums.push((pass.clone(), spent)),
          }

          self.tagged.push(GraphTaggedTime {
            tag: slot.tag,
            passes: pass.passes.clone(),
            gpu_time: spent as f32,
          });

          if !owners.contains(&pass.owner) {
            owners.push(pass.owner);
          }
        }

        // Each owner's frame counted once, whatever it ran.
        for owner in owners {
          match self.frames.iter_mut().find(|(it, _)| *it == owner) {
            Some((_, frames)) => *frames += 1,
            None => self.frames.push((owner, 1)),
          }
        }
      }

      slot.resolve.read.unmap();
      slot.set_state(TimerSlot::IDLE);
    }

    let excess: usize = self.tagged.len().saturating_sub(Self::TAGGED_MOST);

    self.tagged.drain(..excess);
  }
}
