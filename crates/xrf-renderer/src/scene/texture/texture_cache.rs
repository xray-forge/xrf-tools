use std::borrow::Borrow;
use std::collections::{BTreeSet, VecDeque};
use std::num::NonZeroU32;
use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::time::Instant;

use xrf_collections::{HashMap, HashSet};

use crate::contract::report::texture::render_texture_group::RenderTextureGroup;
use crate::contract::report::texture::render_texture_report::RenderTextureReport;
use crate::contract::report::texture::render_texture_state::RenderTextureState;
use crate::host::render_asset_source::RenderAssetSource;
use crate::scene::texture::environment_slots::EnvironmentSlots;
use crate::scene::texture::sequence::played_sequence::PlayedSequence;
use crate::scene::texture::texture_cache::texture_load::TextureLoad;
use crate::scene::texture::texture_cache::texture_slot::TextureSlot;
use crate::scene::texture::texture_cache::texture_upload::TextureUpload;
use crate::scene::texture::texture_role::TextureRole;
use crate::thread::queue::loader_receiver::LoaderReceiver;
use crate::thread::queue::render_workers::RenderWorkers;

mod texture_cache_binding;
mod texture_cache_loads;
mod texture_cache_sequences;
mod texture_cache_uploads;
mod texture_load;
mod texture_reader;
mod texture_slot;
mod texture_upload;

/// Slots a bindless array holds at most, below what any adapter meeting the baseline offers.
const MAX_SLOTS: u32 = 16_384;

/// Every texture the renderer's scenes sample, once each by scope and reference, in one bindless array: a material
/// names its texture by slot, so draws are never split by texture. A slot no scene samples any more is freed and given
/// to the next texture asked for.
pub(crate) struct TextureCache {
  layout: wgpu::BindGroupLayout,
  sampler: wgpu::Sampler,
  /// The sampler's anisotropy clamp, one for trilinear.
  anisotropy: u16,
  bind_group: wgpu::BindGroup,
  /// The array's slots, the missing texture's first.
  slots: Vec<TextureSlot>,
  /// Slots freed, taken again before the array grows.
  free: Vec<u32>,
  /// Each texture's slot by the scope its source resolves it in, then its reference, so a lookup borrows both.
  by_reference: HashMap<String, HashMap<String, u32>>,
  /// What stands in for a texture of each role while it loads, by `TextureRole as usize`.
  neutral: Vec<wgpu::TextureView>,
  /// What stands in for a base texture that cannot be had.
  checker: wgpu::TextureView,
  /// `texture_lod`: how much coarser than stored the textures load, the engine's rule deciding each one's levels.
  lod: u32,
  /// Whether a terrain's heights are loaded: not resident, their neutral standing in, until a view first reads them.
  is_heights_wanted: bool,
  sender: Sender<TextureLoad>,
  /// Behind a lock only so the cache is shared by the passes a frame records; read with `&mut self`, never locked.
  receiver: LoaderReceiver<TextureLoad>,
  /// Loaded, waiting for a frame's upload budget.
  uploads: VecDeque<TextureUpload>,
  /// The slots whose texture is a sequence, by slot, each playing into its slot's texture.
  sequences: HashMap<u32, PlayedSequence>,
  /// What the sequences' clock counts from, as the engine's continual clock counts from its start.
  started: Instant,
  /// Frames the first upload waiting has waited.
  waited: u32,
  capacity: u32,
  is_dirty: bool,
  environments: EnvironmentSlots,
  workers: RenderWorkers,
}

impl TextureCache {
  /// The slot a surface binds where it names no texture of a kind: mid grey, never sampled by a surface without one.
  pub(crate) const MISSING_SLOT: u32 = 0;

  pub(crate) fn new(device: &wgpu::Device, queue: &wgpu::Queue, workers: &RenderWorkers) -> Self {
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
    let anisotropy: u16 = 8;
    let sampler: wgpu::Sampler = Self::create_sampler(device, anisotropy);
    let missing: wgpu::TextureView = Self::create_solid(device, queue, [128, 128, 128, 255]);
    let neutral: Vec<wgpu::TextureView> = TextureRole::ALL
      .into_iter()
      .map(|role| Self::create_solid(device, queue, role.get_neutral()))
      .collect();
    let checker: wgpu::TextureView = Self::create_checker(device, queue);
    let (sender, receiver) = LoaderReceiver::channel();
    let slots: Vec<TextureSlot> = vec![TextureSlot::new_free(missing, 0)];
    let bind_group: wgpu::BindGroup = Self::create_bind_group(device, &layout, &sampler, &slots);

    Self {
      layout,
      sampler,
      anisotropy,
      bind_group,
      slots,
      neutral,
      checker,
      by_reference: HashMap::new(),
      lod: 0,
      is_heights_wanted: false,
      free: Vec::new(),
      sender,
      receiver,
      uploads: VecDeque::new(),
      sequences: HashMap::new(),
      started: Instant::now(),
      waited: 0,
      capacity,
      is_dirty: false,
      environments: EnvironmentSlots::default(),
      workers: workers.clone(),
    }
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

  /// The bindless group, bound at group 1, below the per-batch groups, so switching batches never re-walks its views.
  pub(crate) fn get_bind_group(&self) -> &wgpu::BindGroup {
    &self.bind_group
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

    let scope: &str = source.get_texture_scope();

    if let Some(&slot) = self.by_reference.get(scope).and_then(|slots| slots.get(reference)) {
      // Asked again by a source opened since, as a level reopened: the file may have changed meanwhile.
      let known: &mut Option<Arc<dyn RenderAssetSource>> = &mut self.slots[slot as usize].source;

      if known.as_ref().is_some_and(|known| !Arc::ptr_eq(known, source)) {
        *known = Some(Arc::clone(source));
        self.recheck(slot);
      }

      return slot;
    }

    let neutral: wgpu::TextureView = self.neutral[role as usize].clone();
    let slot: u32 = match self.free.pop() {
      Some(slot) => {
        let freed: &mut TextureSlot = &mut self.slots[slot as usize];

        *freed = TextureSlot::new_loading(reference, role, source, neutral, freed.generation);

        slot
      }
      None if (self.slots.len() as u32) < self.capacity => {
        self
          .slots
          .push(TextureSlot::new_loading(reference, role, source, neutral, 0));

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
    self
      .by_reference
      .entry(scope.to_owned())
      .or_default()
      .insert(reference.to_owned(), slot);

    if role == TextureRole::TerrainHeight && !self.is_heights_wanted {
      self.slots[slot as usize].state = RenderTextureState::NotResident;
    } else {
      self.load(slot);
    }

    slot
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

  /// Frees every slot but the missing texture's and those some scene still samples, so the next textures asked for
  /// take their places; a load still on its way to a freed slot is dropped when it lands.
  pub(crate) fn retain(&mut self, sampled: &HashSet<u32>) {
    let missing: wgpu::TextureView = self.slots[Self::MISSING_SLOT as usize].view.clone();

    for (index, slot) in self.slots.iter_mut().enumerate() {
      let index: u32 = index as u32;
      let Some(source) = slot.source.as_ref().filter(|_| !sampled.contains(&index)) else {
        continue;
      };
      let scope: &str = source.get_texture_scope();

      if let Some(slots) = self.by_reference.get_mut(scope) {
        slots.remove(&slot.reference);

        if slots.is_empty() {
          self.by_reference.remove(scope);
        }
      }

      self.sequences.remove(&index);
      *slot = TextureSlot::new_free(missing.clone(), slot.generation.wrapping_add(1));
      self.free.push(index);
      self.is_dirty = true;
    }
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
