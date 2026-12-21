use std::borrow::{Borrow, Cow};
use std::collections::BTreeSet;
use std::num::NonZeroU32;
use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::time::Instant;

use xrf_cache::DerivedDataCache;
use xrf_collections::{HashMap, HashSet};
use xrf_renderer_contract::{
  RenderAssetSource, RenderTextureFiltering, RenderTextureGroup, RenderTextureReport, RenderTextureState,
};
use xrf_streaming::{LoadWorkers, LoaderReceiver};

use crate::scene::streaming_pool::StreamingPool;
use crate::scene::streaming_pool_candidate::StreamingPoolCandidate;
use crate::scene::texture::decoded_texture::DecodedTexture;
use crate::scene::texture::environment_slots::EnvironmentSlots;
use crate::scene::texture::sequence::played_sequence::PlayedSequence;
use crate::scene::texture::texture_cache::texture_binding::TextureBinding;
use crate::scene::texture::texture_cache::texture_load::TextureLoad;
use crate::scene::texture::texture_cache::texture_slot::TextureSlot;
use crate::scene::texture::texture_cache::texture_slot_index::TextureSlotIndex;
use crate::scene::texture::texture_role::TextureRole;

mod ready_texture;
mod texture_binding;
mod texture_cache_binding;
mod texture_cache_loads;
mod texture_cache_sequences;
mod texture_cache_updates;
mod texture_load;
mod texture_reader;
mod texture_slot;
mod texture_slot_index;

/// Slots a bindless array holds at most, below what any adapter meeting the baseline offers.
const MAX_SLOTS: u32 = 16_384;

/// Every texture the renderer's scenes sample, once each by scope and reference, in one bindless array: a material
/// names its texture by slot, so draws are never split by texture. A slot no scene samples any more is released, kept
/// for a texture asked again while its streaming pool holds it, and once let go, given to the next texture asked for.
///
/// A loader thread reads each texture, makes it on the GPU and writes its levels into a staging buffer, so the render
/// thread only records each one's copies on the frame's encoder and binds it: no upload budget, and no bytes copied on
/// the render thread or under the queue's lock (`StagedTexture`).
///
/// A terrain's heights load ahead of every other texture queued (`LoadPriority::Critical`): integrated from their
/// bumps, they are the longest loads there are, and queued behind the hundreds of textures a level's sectors bring,
/// they started last and ended its load. A recheck of a resident texture's file waits for the rest: it replaces
/// nothing unless the file changed.
///
/// Its textures are filtered and loaded by the renderer's settings, but for what an object's picture asks of its own: a
/// view of one binds the array with another sampler, and a source saying how finely its textures load has them in slots
/// apart.
pub(crate) struct TextureCache {
  layout: wgpu::BindGroupLayout,
  /// The array bound with each filtering asked for, the renderer's first.
  bindings: Vec<TextureBinding>,
  /// The array's slots, the missing texture's first.
  slots: Vec<TextureSlot>,
  /// Slots freed, taken again before the array grows.
  free: Vec<u32>,
  index: TextureSlotIndex,
  /// What stands in for a texture of each role while it loads, by `TextureRole as usize`.
  neutral: Vec<wgpu::TextureView>,
  /// What stands in for a base texture that cannot be had.
  checker: wgpu::TextureView,
  /// `texture_lod`: how much coarser than stored the textures load whose source does not say, the engine's rule
  /// deciding each one's levels.
  lod: u32,
  /// Whether a terrain's heights are loaded: not resident, their neutral standing in, until a view first reads them.
  is_heights_wanted: bool,
  sender: Sender<TextureLoad>,
  /// Behind a lock only so the cache is shared by the passes a frame records; read with `&mut self`, never locked.
  receiver: LoaderReceiver<TextureLoad>,
  /// The slots whose texture is a sequence, by slot, each playing into its slot's texture.
  sequences: HashMap<u32, PlayedSequence>,
  /// What the sequences' clock counts from, as the engine's continual clock counts from its start.
  started: Instant,
  capacity: u32,
  is_dirty: bool,
  /// Sweeps run so far, which order its released slots oldest first.
  sweeps: u64,
  environments: EnvironmentSlots,
  /// The workers the loads of slots asked for go under: those of the scene taking its frame in (`ask_as`), else the
  /// renderer's own, at a shown level's priority.
  asker: LoadWorkers,
  /// What the loader threads make textures and their staging buffers on.
  device: wgpu::Device,
  /// Where the loader threads keep the textures they derive for the next run, if anywhere.
  derived_data: Option<Arc<dyn DerivedDataCache>>,
}

impl TextureCache {
  /// The slot a surface binds where it names no texture of a kind: mid grey, never sampled by a surface without one.
  pub(crate) const MISSING_SLOT: u32 = 0;

  pub(crate) fn new(device: &wgpu::Device, queue: &wgpu::Queue, workers: &LoadWorkers) -> Self {
    // The environment cubes a translucent draw binds beside the array share the stage's budget.
    let capacity: u32 = device
      .limits()
      .max_binding_array_elements_per_shader_stage
      .saturating_sub(EnvironmentSlots::COUNT)
      .clamp(1, MAX_SLOTS);
    let layout: wgpu::BindGroupLayout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
      label: Some("textures"),
      entries: &[
        wgpu::BindGroupLayoutEntry {
          binding: 0,
          visibility: wgpu::ShaderStages::FRAGMENT | wgpu::ShaderStages::COMPUTE,
          ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
          },
          count: NonZeroU32::new(capacity),
        },
        wgpu::BindGroupLayoutEntry {
          binding: 1,
          visibility: wgpu::ShaderStages::FRAGMENT | wgpu::ShaderStages::COMPUTE,
          ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
          count: None,
        },
      ],
    });
    let missing: wgpu::TextureView = Self::create_solid(device, queue, [128, 128, 128, 255]);
    let neutral: Vec<wgpu::TextureView> = TextureRole::ALL
      .into_iter()
      .map(|role| Self::create_solid(device, queue, role.get_neutral()))
      .collect();
    let checker: wgpu::TextureView = Self::create_checker(device, queue);
    let (sender, receiver) = LoaderReceiver::channel();
    let slots: Vec<TextureSlot> = vec![TextureSlot::new_free(missing, Arc::default())];
    let binding: TextureBinding = TextureBinding::new(device, &layout, &slots, RenderTextureFiltering::default());

    Self {
      layout,
      bindings: vec![binding],
      slots,
      neutral,
      checker,
      index: TextureSlotIndex::default(),
      lod: 0,
      is_heights_wanted: false,
      free: Vec::new(),
      sender,
      receiver,
      sequences: HashMap::new(),
      started: Instant::now(),
      capacity,
      is_dirty: false,
      sweeps: 0,
      environments: EnvironmentSlots::default(),
      asker: workers.clone(),
      device: device.clone(),
      derived_data: None,
    }
  }

  /// The cache with the textures its loader threads derive kept in `derived_data` for the next run, a terrain's heights
  /// integrated from its bump among them; with none, each is derived again every run.
  pub(crate) fn with_derived_data_cache(self, derived_data: Option<Arc<dyn DerivedDataCache>>) -> Self {
    Self { derived_data, ..self }
  }

  /// The cubes the scenes' surfaces name as their environment.
  pub(crate) fn get_environments(&self) -> &EnvironmentSlots {
    &self.environments
  }

  pub(crate) fn get_environments_mut(&mut self) -> &mut EnvironmentSlots {
    &mut self.environments
  }

  pub(crate) fn get_layout(&self) -> &wgpu::BindGroupLayout {
    &self.layout
  }

  /// Runs `then` with the slots it asks for loaded under `workers`, a scene's level's, so a texture loads at the
  /// priority of the most urgent scene asking for it: one still loading for a scene behind is moved under one ahead
  /// that asks for it too.
  pub(crate) fn ask_as<R>(&mut self, workers: &LoadWorkers, then: impl FnOnce(&mut Self) -> R) -> R {
    let outer: LoadWorkers = std::mem::replace(&mut self.asker, workers.clone());
    let result: R = then(self);

    self.asker = outer;

    result
  }

  /// The slot a texture reference samples from, loading it on a loader thread the first time its source's scope asks
  /// for it; until it loads, its role's neutral stands in. It is noted in `sampled`, every slot the asker samples, which
  /// its scene lists for as long as the asker draws: a slot no scene lists is freed (`retain`).
  pub(crate) fn request(
    &mut self,
    reference: &str,
    role: TextureRole,
    source: &Arc<dyn RenderAssetSource>,
    sampled: &mut BTreeSet<u32>,
  ) -> u32 {
    let slot: u32 = self.find_or_load(reference, role, source);

    if slot != Self::MISSING_SLOT {
      sampled.insert(slot);
    }

    slot
  }

  /// A reference's slot, one of its own taken and its load started where it has none yet; the missing texture's for no
  /// reference, or past the slots there are.
  fn find_or_load(&mut self, reference: &str, role: TextureRole, source: &Arc<dyn RenderAssetSource>) -> u32 {
    if reference.is_empty() {
      return Self::MISSING_SLOT;
    }

    let (lod, scope): (Option<u32>, Cow<'_, str>) = (
      source.get_texture_lod(),
      Self::format_slot_scope(source.as_ref(), reference, role),
    );

    if let Some(slot) = self.index.find(lod, &scope, reference) {
      // Released, it is sampled again, and no slot asked for before the next sweep takes its place.
      self.slots[slot as usize].released = None;

      // Asked again by a source opened since, as a level reopened: the file may have changed meanwhile.
      let known: &mut Option<Arc<dyn RenderAssetSource>> = &mut self.slots[slot as usize].source;

      if known.as_ref().is_some_and(|known| !Arc::ptr_eq(known, source)) {
        *known = Some(Arc::clone(source));
        self.recheck(slot);
      } else if self.is_asked_sooner(slot) {
        self.load_again(slot);
      }

      return slot;
    }

    let neutral: wgpu::TextureView = self.neutral[role as usize].clone();
    let slot: u32 = match self.free.pop().or_else(|| self.evict_oldest()) {
      Some(slot) => {
        let freed: &mut TextureSlot = &mut self.slots[slot as usize];

        *freed = TextureSlot::new_loading(reference, &scope, role, source, neutral, Arc::clone(&freed.generation));

        slot
      }
      None if (self.slots.len() as u32) < self.capacity => {
        self.slots.push(TextureSlot::new_loading(
          reference,
          &scope,
          role,
          source,
          neutral,
          Arc::default(),
        ));

        self.slots.len() as u32 - 1
      }
      None => {
        log::warn!(
          "Texture '{reference}' exceeds the {} the renderer binds at once",
          self.capacity
        );

        return Self::MISSING_SLOT;
      }
    };

    self.is_dirty = true;
    self.index.insert(lod, &scope, reference, slot);

    if role == TextureRole::TerrainHeight && !self.is_heights_wanted {
      self.slots[slot as usize].state = RenderTextureState::NotResident;
    } else {
      self.load(slot);
    }

    slot
  }

  /// The scope a reference's slot is kept under: its source's for it; a rebuilt cut-out's apart from the file's own, so
  /// a diffuse of the same name keeps its colour as shipped; and for a terrain's heights, integrated from their bump
  /// where they have no file of their own, its bump's beside it, so heights are shared only where both are.
  fn format_slot_scope<'a>(source: &'a dyn RenderAssetSource, reference: &str, role: TextureRole) -> Cow<'a, str> {
    let scope: &str = source.get_texture_scope(reference);

    if role == TextureRole::CutOutBase {
      return Cow::Owned(format!("{scope}\n{}", DecodedTexture::DERIVED_CUT_OUT_BUCKET));
    }

    if role != TextureRole::TerrainHeight {
      return Cow::Borrowed(scope);
    }

    Cow::Owned(format!(
      "{scope}\n{}",
      source.get_texture_scope(&TextureRole::get_heights_bump(reference))
    ))
  }

  /// Whether every one of some slots is uploaded or given up on.
  pub(crate) fn is_settled(&self, slots: impl IntoIterator<Item = impl Borrow<u32>>) -> bool {
    slots.into_iter().all(|slot| self.is_slot_settled(*slot.borrow()))
  }

  /// Of some slots, how many are uploaded or given up on.
  pub(crate) fn count_settled(&self, slots: impl IntoIterator<Item = impl Borrow<u32>>) -> u32 {
    slots
      .into_iter()
      .filter(|slot| self.is_slot_settled(*slot.borrow()))
      .count() as u32
  }

  /// Bytes every texture it holds takes on the GPU, sampled or released.
  pub(crate) fn count_held(&self) -> u64 {
    self.slots.iter().map(|slot| slot.bytes).sum()
  }

  /// Of some slots, the bytes their textures hold on the GPU, uploaded ones alone.
  pub(crate) fn count_bytes(&self, slots: impl IntoIterator<Item = impl Borrow<u32>>) -> u64 {
    slots
      .into_iter()
      .filter_map(|slot| self.slots.get(*slot.borrow() as usize))
      .map(|slot| slot.bytes)
      .sum()
  }

  fn is_slot_settled(&self, slot: u32) -> bool {
    self
      .slots
      .get(slot as usize)
      .is_none_or(|slot| slot.state != RenderTextureState::Loading)
  }

  /// Whether a slot holds an uploaded distortion map with no blue, which never blurs the frame.
  ///
  /// False while it loads, while a placeholder stands in, or for any other role.
  pub(crate) fn is_blue_free(&self, slot: u32) -> bool {
    self.slots.get(slot as usize).is_some_and(|slot| slot.is_blue_free)
  }

  /// What became of some slots' textures.
  pub(crate) fn describe<'a>(
    &self,
    slots: impl IntoIterator<Item = &'a u32>,
    group: RenderTextureGroup,
  ) -> Vec<RenderTextureReport> {
    slots
      .into_iter()
      .filter_map(|slot| self.slots.get(*slot as usize))
      .map(|slot| RenderTextureReport {
        reference: slot.reference.clone(),
        state: slot.state.clone(),
        group,
      })
      .collect()
  }

  /// Releases every slot no scene samples any more, those not yet uploaded freed at once, and frees the oldest released
  /// until every texture fits `pool`, all of them where the GPU `is_short` of memory. A freed slot takes the next
  /// texture asked for; a load still on its way to it is not started, or dropped when it lands.
  pub(crate) fn retain(&mut self, sampled: &HashSet<u32>, pool: &mut StreamingPool, is_short: bool) {
    self.sweeps += 1;

    let mut freed: Vec<u32> = Vec::new();
    let mut released: Vec<StreamingPoolCandidate<u32, u64, 1>> = Vec::new();

    for (index, slot) in self.slots.iter_mut().enumerate() {
      let index: u32 = index as u32;

      if slot.source.is_none() || sampled.contains(&index) {
        slot.released = None;
      } else if slot.bytes == 0 {
        freed.push(index);
      } else {
        released.push(StreamingPoolCandidate {
          key: index,
          released: *slot.released.get_or_insert(self.sweeps),
          bytes: [slot.bytes],
        });
      }
    }

    pool.hold(self.count_held());
    freed.extend(StreamingPool::evict(released, [pool], is_short));

    for index in freed {
      self.free_slot(index);
    }
  }

  /// Frees the slot released longest ago, for a texture asked for with every slot taken; none where none is released.
  fn evict_oldest(&mut self) -> Option<u32> {
    let oldest: u32 = (0..self.slots.len() as u32)
      .filter_map(|index| Some((index, self.slots[index as usize].released?)))
      .min_by_key(|(_, released)| *released)?
      .0;

    self.free_slot(oldest);

    self.free.pop()
  }

  /// Takes a slot back from its texture, showing the missing one, and lists it free.
  fn free_slot(&mut self, index: u32) {
    let missing: wgpu::TextureView = self.slots[Self::MISSING_SLOT as usize].view.clone();
    let slot: &mut TextureSlot = &mut self.slots[index as usize];

    if let Some(source) = slot.source.as_ref() {
      self
        .index
        .remove(source.get_texture_lod(), &slot.scope, &slot.reference);
    }

    self.sequences.remove(&index);
    slot.drop_loads();
    *slot = TextureSlot::new_free(missing, Arc::clone(&slot.generation));
    self.free.push(index);
    self.is_dirty = true;
  }

  /// Levels the engine drops off a texture's top at `texture_lod` (`get_texture_load_lod`): none to one, one to three,
  /// two at four; a texture its `reduce_lod_texture_list` names a step sooner, none at nought (the address space
  /// allowing).
  pub(crate) fn get_dropped_levels(lod: u32, is_reduced: bool) -> u32 {
    match (is_reduced, lod) {
      (true, 0) | (false, 0..=1) => 0,
      (true, 1..=2) | (false, 2..=3) => 1,
      _ => 2,
    }
  }
}
