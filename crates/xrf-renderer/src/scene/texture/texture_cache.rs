use std::borrow::{Borrow, Cow};
use std::collections::VecDeque;
use std::num::NonZeroU32;
use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

use xrf_cache::DerivedDataCache;
use xrf_collections::{BTreeSet, HashMap, HashSet};
use xrf_material::TerrainMaterialLayer;
use xrf_renderer_contract::{
  RenderAssetSource, RenderTextureFiltering, RenderTextureGroup, RenderTextureQuality, RenderTextureReport,
  RenderTextureState,
};
use xrf_renderer_core::UploadContext;
use xrf_streaming::{LoadWorkers, LoaderReceiver};

use crate::scene::streaming_pool::StreamingPool;
use crate::scene::streaming_pool_candidate::StreamingPoolCandidate;
use crate::scene::texture::environment_slots::EnvironmentSlots;
use crate::scene::texture::sequence::played_sequence::PlayedSequence;
use crate::scene::texture::streaming::texture_footprints::TextureFootprints;
use crate::scene::texture::texture_cache::texture_binding::TextureBinding;
use crate::scene::texture::texture_cache::texture_binding_source::TextureBindingSource;
use crate::scene::texture::texture_cache::texture_load::TextureLoad;
use crate::scene::texture::texture_cache::texture_request::TextureRequest;
use crate::scene::texture::texture_cache::texture_slot::TextureSlot;
use crate::scene::texture::texture_cache::texture_slot_index::TextureSlotIndex;
use crate::scene::texture::texture_mip_policy::TextureMipPolicy;
use crate::scene::texture::texture_role::TextureRole;

mod derived_diffuse;
mod derived_heights;
mod ready_texture;
mod rebuilt_diffuse;
mod streamed_texture_read;
mod texture_binding;
mod texture_binding_source;
mod texture_cache_binding;
mod texture_cache_loads;
mod texture_cache_mips;
mod texture_cache_sequences;
mod texture_cache_updates;
mod texture_load;
mod texture_reader;
mod texture_request;
mod texture_slot;
mod texture_slot_index;

/// Most slots in the bindless array, less than any adapter meeting the baseline offers.
const MAX_SLOTS: u32 = 16_384;

/// Textures sampled by every scene, once each by scope and reference, in one bindless array.
///
/// A slot no scene samples is released: it is kept for a new request while its streaming pool has room, then freed for
/// another texture. One of an evicted scene is freed without waiting for the room (`TextureCache::expire`).
///
/// Loader threads read each texture, create it on the GPU and fill its staging buffer, so the render thread only
/// records copies and binds it (`StagedTexture`). Terrain heights load first (`LoadPriority::Critical`), since
/// integrating them from their bumps takes longest. Rechecks of resident textures wait for the other loads.
///
/// Filtering and texture quality follow the renderer's settings. An object's picture may use its own: its view binds the
/// array with another sampler, and a source with its own quality gets separate slots.
///
/// The textures of the levels' own surfaces are streamed: `TextureStreamer` sets the size each needs, and the texture is
/// loaded again with other mips when it changes (`TextureMipPolicy`). Its first read looks up the size by itself, once
/// the views are measured.
pub(crate) struct TextureCache {
  layout: wgpu::BindGroupLayout,
  /// Bindings of the array, one a filtering, the renderer's first.
  bindings: Vec<TextureBinding>,
  /// Slots of the array, the missing texture's first.
  slots: Vec<TextureSlot>,
  /// Freed slots, reused before the array grows.
  free: Vec<u32>,
  index: TextureSlotIndex,
  /// Placeholder for a loading texture of each role, by `TextureRole as usize`.
  neutral: Vec<wgpu::TextureView>,
  /// Placeholder for a missing base texture.
  checker: wgpu::TextureView,
  /// Texture quality of sources without their own.
  quality: RenderTextureQuality,
  /// Whether the streamed textures keep only the mips their views need, or every mip of their quality.
  is_streaming: bool,
  /// Footprints by which loader threads choose the mips of a streamed texture's first read.
  footprints: TextureFootprints,
  /// Whether terrain heights are loaded; until a view first reads them, their neutral placeholder is bound.
  is_heights_wanted: bool,
  sender: Sender<TextureLoad>,
  /// Locked only so passes can share the cache; read through `&mut self` without locking.
  receiver: LoaderReceiver<TextureLoad>,
  /// Loads received but not recorded yet, for a frame that copies only so much.
  arrivals: VecDeque<TextureLoad>,
  /// Sequences by slot, each playing into its slot's texture.
  sequences: HashMap<u32, PlayedSequence>,
  /// Start of the sequences' clock, like the engine's continual clock.
  started: Instant,
  capacity: u32,
  /// Whether a slot changed since the array was bound.
  is_dirty: bool,
  /// Whether one was freed, so the array's binding still holds its texture.
  is_freed: bool,
  /// Whether a slot got other mips of its texture since the array was bound, which can wait `MIP_BIND_INTERVAL`.
  has_changed_mips: bool,
  /// Time of the last binding.
  bound_at: Instant,
  /// Size of each slot's file (`TextureMipChain`), by which a cut-out's alpha is raised whichever mips are resident.
  sizes: wgpu::Buffer,
  queue: wgpu::Queue,
  /// Counter raised when a texture is uploaded or the quality changes, by which the streamer chooses mips again.
  revision: u64,
  /// Sweeps so far, which order the released slots.
  sweeps: u64,
  environments: EnvironmentSlots,
  /// Workers for new loads: those of the scene being updated (`load_with`), else the renderer's, at a shown level's
  /// priority.
  workers: LoadWorkers,
  /// Creates the textures and staging buffers of loader threads.
  uploads: UploadContext,
  /// Persistent cache of the textures loader threads derive, if any.
  derived_data: Option<Arc<dyn DerivedDataCache>>,
}

impl TextureCache {
  /// Slot bound where a surface names no texture of a kind: mid grey, and never sampled then.
  pub(crate) const MISSING_SLOT: u32 = 0;

  /// Size every streamed texture keeps, so a view that turns or jumps never meets one much coarser than it needs.
  pub(crate) const MIN_STREAMED_SIZE: u32 = 512;

  /// Most bytes of new textures a frame of play copies, past which the next frame goes on: about a millisecond of the
  /// GPU's copies over PCIe.
  const PLAY_COPY_BYTES: u64 = 16 * 1024 * 1024;

  /// Least time between bindings that only change mips. A binding takes over half a millisecond on a whole level.
  const MIP_BIND_INTERVAL: Duration = Duration::from_millis(250);

  pub(crate) fn new(device: &wgpu::Device, queue: &wgpu::Queue, workers: &LoadWorkers) -> Self {
    // The environment cubes a translucent draw also binds share the stage's limit.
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
        wgpu::BindGroupLayoutEntry {
          binding: 2,
          visibility: wgpu::ShaderStages::FRAGMENT | wgpu::ShaderStages::COMPUTE,
          ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Storage { read_only: true },
            has_dynamic_offset: false,
            min_binding_size: None,
          },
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
    let sizes: wgpu::Buffer = device.create_buffer(&wgpu::BufferDescriptor {
      label: Some("texture sizes"),
      size: u64::from(capacity) * size_of::<[u32; 2]>() as u64,
      usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
      mapped_at_creation: false,
    });
    let binding: TextureBinding = TextureBinding::new(
      device,
      &layout,
      &TextureBindingSource {
        slots: &slots,
        sizes: &sizes,
      },
      RenderTextureFiltering::default(),
    );

    Self {
      layout,
      bindings: vec![binding],
      slots,
      neutral,
      checker,
      index: TextureSlotIndex::default(),
      quality: RenderTextureQuality::default(),
      is_streaming: false,
      footprints: TextureFootprints::default(),
      is_heights_wanted: false,
      free: Vec::new(),
      sender,
      receiver,
      arrivals: VecDeque::new(),
      sequences: HashMap::new(),
      started: Instant::now(),
      capacity,
      is_dirty: false,
      is_freed: false,
      has_changed_mips: false,
      bound_at: Instant::now(),
      sizes,
      queue: queue.clone(),
      revision: 0,
      sweeps: 0,
      environments: EnvironmentSlots::default(),
      workers: workers.clone(),
      uploads: UploadContext::new(device),
      derived_data: None,
    }
  }

  /// Returns the cache with derived textures, such as terrain heights, kept in `derived_data` between runs; `None`
  /// derives them again every run.
  pub(crate) fn with_derived_data_cache(self, derived_data: Option<Arc<dyn DerivedDataCache>>) -> Self {
    Self { derived_data, ..self }
  }

  /// Returns the context in which loader threads create and stage what they upload.
  pub(crate) fn get_uploads(&self) -> &UploadContext {
    &self.uploads
  }

  /// Returns the environment cubes named by the scenes' surfaces.
  pub(crate) fn get_environments(&self) -> &EnvironmentSlots {
    &self.environments
  }

  pub(crate) fn get_environments_mut(&mut self) -> &mut EnvironmentSlots {
    &mut self.environments
  }

  pub(crate) fn get_layout(&self) -> &wgpu::BindGroupLayout {
    &self.layout
  }

  /// Runs `then` with its requested slots loaded on `workers`.
  ///
  /// A texture still loading for a less urgent scene moves to `workers` when they are more urgent.
  pub(crate) fn load_with<R>(&mut self, workers: &LoadWorkers, then: impl FnOnce(&mut Self) -> R) -> R {
    let outer: LoadWorkers = std::mem::replace(&mut self.workers, workers.clone());
    let result: R = then(self);

    self.workers = outer;

    result
  }

  /// Returns the slot of a texture reference, and starts loading it the first time its source's scope asks for it. Its
  /// role's neutral is bound until then.
  ///
  /// The slot is added to `sampled`, which the scene must list while it draws, since `retain` releases slots no scene
  /// lists.
  pub(crate) fn request(
    &mut self,
    reference: &str,
    role: TextureRole,
    source: &Arc<dyn RenderAssetSource>,
    sampled: &mut BTreeSet<u32>,
  ) -> u32 {
    let policy: TextureMipPolicy = role.get_mip_policy(false);

    self.find_sampled(
      TextureRequest {
        reference,
        role,
        normal_map: None,
        policy,
        source,
      },
      sampled,
    )
  }

  /// Requests a texture as `request` does for a surface whose texture density the streamer knows, so only the mips the
  /// views need stay resident while every request for it is such a one.
  pub(crate) fn request_streamed(
    &mut self,
    reference: &str,
    role: TextureRole,
    source: &Arc<dyn RenderAssetSource>,
    sampled: &mut BTreeSet<u32>,
  ) -> u32 {
    // A sequence's frames are copied over at one size.
    let policy: TextureMipPolicy = role.get_mip_policy(!source.is_texture_sequence(reference));

    self.find_sampled(
      TextureRequest {
        reference,
        role,
        normal_map: None,
        policy,
        source,
      },
      sampled,
    )
  }

  /// Requests a texture as `request` does for one that packs many pictures, such as a sheet of sprite frames, so each
  /// keeps its texels at any texture quality.
  pub(crate) fn request_atlas(
    &mut self,
    reference: &str,
    role: TextureRole,
    source: &Arc<dyn RenderAssetSource>,
    sampled: &mut BTreeSet<u32>,
  ) -> u32 {
    self.find_sampled(
      TextureRequest {
        reference,
        role,
        normal_map: None,
        policy: TextureMipPolicy::Unlimited,
        source,
      },
      sampled,
    )
  }

  /// Requests the height of a terrain's `layer` as `request` does, or as `request_streamed` does when it
  /// `is_streamed`. It is derived from the layer's normal map when it has no file of its own.
  pub(crate) fn request_height(
    &mut self,
    layer: &TerrainMaterialLayer,
    is_streamed: bool,
    source: &Arc<dyn RenderAssetSource>,
    sampled: &mut BTreeSet<u32>,
  ) -> u32 {
    let role: TextureRole = TextureRole::TerrainHeight;

    self.find_sampled(
      TextureRequest {
        reference: &layer.height_texture,
        role,
        normal_map: Some(&layer.normal_map_texture),
        policy: role.get_mip_policy(is_streamed),
        source,
      },
      sampled,
    )
  }

  /// Returns the slot of a `request` and adds it to `sampled`.
  fn find_sampled(&mut self, request: TextureRequest<'_>, sampled: &mut BTreeSet<u32>) -> u32 {
    let slot: u32 = self.find_or_load(request);

    if slot != Self::MISSING_SLOT {
      sampled.insert(slot);
    }

    slot
  }

  /// Returns the slot of a `request`, taking a new one and starting its load if needed. Returns `MISSING_SLOT` for an
  /// empty reference or when no slot is left.
  fn find_or_load(&mut self, request: TextureRequest<'_>) -> u32 {
    let TextureRequest {
      reference,
      role,
      policy,
      source,
      ..
    } = request;

    if reference.is_empty() {
      return Self::MISSING_SLOT;
    }

    let quality: Option<RenderTextureQuality> = source.get_texture_quality();
    let scope: Cow<'_, str> = Self::format_slot_scope(&request);

    if let Some(slot) = self.index.find(quality, &scope, reference) {
      let held: &mut TextureSlot = &mut self.slots[slot as usize];

      // A released slot is requested afresh, and back in use, so the next sweep does not evict it.
      let requested: TextureMipPolicy = match held.released.take() {
        Some(_) => policy,
        None => held.policy.max(policy),
      };

      if requested == TextureMipPolicy::Streamed && held.policy != requested {
        held.start_streaming();
      }

      held.policy = requested;
      held.is_expired = false;
      self.update_mips(slot);

      // Requested by a newer source, such as a reopened level, so its file may have changed.
      let known: &mut Option<Arc<dyn RenderAssetSource>> = &mut self.slots[slot as usize].source;

      if known.as_ref().is_some_and(|known| !Arc::ptr_eq(known, source)) {
        *known = Some(Arc::clone(source));
        self.recheck(slot);
      } else if self.is_more_urgent(slot) {
        self.load_again(slot);
      }

      return slot;
    }

    let neutral: wgpu::TextureView = self.neutral[role as usize].clone();
    let slot: u32 = match self.free.pop().or_else(|| self.evict_oldest()) {
      Some(slot) => {
        let freed: &mut TextureSlot = &mut self.slots[slot as usize];

        *freed = TextureSlot::new_loading(request, &scope, neutral, Arc::clone(&freed.generation));

        slot
      }
      None if (self.slots.len() as u32) < self.capacity => {
        self
          .slots
          .push(TextureSlot::new_loading(request, &scope, neutral, Arc::default()));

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
    self.index.insert(quality, &scope, reference, slot);

    if role == TextureRole::TerrainHeight && !self.is_heights_wanted {
      self.slots[slot as usize].state = RenderTextureState::NotResident;
    } else {
      self.load(slot);
    }

    slot
  }

  /// Returns the scope that keys a reference's slot, the source's own for most textures.
  ///
  /// A rebuilt diffuse adds its bucket, which keeps it apart from the file as shipped; a sequence is never rebuilt. A
  /// height adds its normal map and that one's scope, from which it may be derived.
  fn format_slot_scope<'a>(request: &TextureRequest<'a>) -> Cow<'a, str> {
    let TextureRequest {
      reference,
      role,
      normal_map,
      source,
      ..
    } = *request;
    let scope: &str = source.get_texture_scope(reference);

    if let Some(alpha) = role.get_rebuilt_alpha()
      && !source.is_texture_sequence(reference)
    {
      return Cow::Owned(format!("{scope}\n{}", alpha.get_bucket()));
    }

    normal_map.map_or(Cow::Borrowed(scope), |normal_map| {
      Cow::Owned(format!(
        "{scope}\n{}\n{normal_map}",
        source.get_texture_scope(normal_map)
      ))
    })
  }

  /// Returns whether each of `slots` is uploaded or has failed.
  pub(crate) fn is_settled(&self, slots: impl IntoIterator<Item = impl Borrow<u32>>) -> bool {
    slots.into_iter().all(|slot| self.is_slot_settled(*slot.borrow()))
  }

  /// Counts the `slots` that are uploaded or have failed.
  pub(crate) fn count_settled(&self, slots: impl IntoIterator<Item = impl Borrow<u32>>) -> u32 {
    slots
      .into_iter()
      .filter(|slot| self.is_slot_settled(*slot.borrow()))
      .count() as u32
  }

  /// Returns the GPU bytes of every texture held, sampled or released.
  pub(crate) fn count_held(&self) -> u64 {
    self.slots.iter().map(|slot| slot.bytes).sum()
  }

  /// Returns the GPU bytes of the textures in use, without the released ones.
  pub(crate) fn count_used(&self) -> u64 {
    self
      .slots
      .iter()
      .filter(|slot| slot.released.is_none())
      .map(|slot| slot.bytes)
      .sum()
  }

  /// Returns the GPU bytes of the uploaded textures in `slots`.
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

  /// Returns whether a slot holds an uploaded distortion map with no blue, which never blurs the frame.
  ///
  /// False while it loads, while a placeholder stands in, or for any other role.
  pub(crate) fn is_blue_free(&self, slot: u32) -> bool {
    self.slots.get(slot as usize).is_some_and(|slot| slot.is_blue_free)
  }

  /// Reports the textures of some slots.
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

  /// Marks `slots` to be freed by the first [`Self::retain`] that finds them unsampled, whatever room their pool has.
  pub(crate) fn expire(&mut self, slots: impl IntoIterator<Item = u32>) {
    for slot in slots {
      self.slots[slot as usize].is_expired = true;
    }
  }

  /// Releases every slot no scene samples, then frees the oldest released ones until the textures fit `pool`, or all of
  /// them when the GPU `is_short` of memory.
  ///
  /// An expired slot is freed at once, as is one not yet uploaded; its load is skipped, or dropped when it finishes.
  pub(crate) fn retain(&mut self, sampled: &HashSet<u32>, pool: &mut StreamingPool, is_short: bool) {
    self.sweeps += 1;

    let mut freed: Vec<u32> = Vec::new();
    let mut released: Vec<StreamingPoolCandidate<u32, u64, 1>> = Vec::new();

    for (index, slot) in self.slots.iter_mut().enumerate() {
      let index: u32 = index as u32;

      if slot.source.is_none() || sampled.contains(&index) {
        slot.released = None;
        slot.is_expired = false;
      } else if slot.bytes == 0 || slot.is_expired {
        freed.push(index);
      } else {
        released.push(StreamingPoolCandidate {
          key: index,
          last_used: *slot.released.get_or_insert(self.sweeps),
          bytes: [slot.bytes],
        });
      }
    }

    pool.hold(self.count_held());

    let least: usize = if is_short { released.len() } else { 0 };

    freed.extend(StreamingPool::evict(released, [pool], least));

    for index in freed {
      self.free_slot(index);
    }
  }

  /// Frees and returns the slot released longest ago, or `None` when none is released.
  fn evict_oldest(&mut self) -> Option<u32> {
    let oldest: u32 = (0..self.slots.len() as u32)
      .filter_map(|index| Some((index, self.slots[index as usize].released?)))
      .min_by_key(|(_, released)| *released)?
      .0;

    self.free_slot(oldest);

    self.free.pop()
  }

  /// Frees a slot, which then shows the missing texture.
  fn free_slot(&mut self, index: u32) {
    let missing: wgpu::TextureView = self.slots[Self::MISSING_SLOT as usize].view.clone();
    let slot: &mut TextureSlot = &mut self.slots[index as usize];

    if let Some(source) = slot.source.as_ref() {
      self
        .index
        .remove(source.get_texture_quality(), &slot.scope, &slot.reference);
    }

    self.sequences.remove(&index);
    slot.drop_loads();
    *slot = TextureSlot::new_free(missing, Arc::clone(&slot.generation));
    self.free.push(index);
    self.is_dirty = true;
    self.is_freed = true;
  }
}
