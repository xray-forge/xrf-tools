use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use xrf_renderer_contract::{RenderAssetSource, RenderTextureState, get_texture_name};
use xrf_streaming::{LoadNode, LoadPriority, StagingBudget};

use crate::scene::texture::loaded_texture::LoadedTexture;
use crate::scene::texture::texture_cache::TextureCache;
use crate::scene::texture::texture_cache::ready_texture::ReadyTexture;
use crate::scene::texture::texture_cache::texture_load::TextureLoad;
use crate::scene::texture::texture_cache::texture_reader::TextureReader;
use crate::scene::texture::texture_cache::texture_slot::TextureSlot;
use crate::scene::texture::texture_role::TextureRole;

impl TextureCache {
  /// Loads every texture again at `texture_lod`, where it changed, but those whose source says how finely they load:
  /// each keeps what it shows until its new levels land.
  pub(crate) fn set_lod(&mut self, lod: u32) {
    if lod == self.lod {
      return;
    }

    self.lod = lod;

    for slot in 0..self.slots.len() as u32 {
      if self.slots[slot as usize].is_resident() && self.slots[slot as usize].get_own_lod().is_none() {
        self.load_again(slot);
      }
    }
  }

  /// Loads the terrains' heights from now on, those not resident among them, once a view first reads them: each costs
  /// an integration where the installation brings none, so they wait for parallax occlusion or the height maps view.
  pub(crate) fn want_heights(&mut self) {
    if self.is_heights_wanted {
      return;
    }

    self.is_heights_wanted = true;

    for slot in 0..self.slots.len() as u32 {
      let state: &mut RenderTextureState = &mut self.slots[slot as usize].state;

      if *state == RenderTextureState::NotResident {
        *state = RenderTextureState::Loading;
        self.load(slot);
      }
    }
  }

  /// Loads again every texture of these file names (lowercase, without directory or extension), whatever its scope, and
  /// a terrain's heights where its bump is among them, their sources first forgetting where they resolved: their files
  /// changed. Each keeps what it shows until its new levels land.
  pub(crate) fn reload(&mut self, names: &[String]) {
    let mut forgotten: Vec<Arc<dyn RenderAssetSource>> = Vec::new();

    for index in 0..self.slots.len() {
      let slot: &TextureSlot = &self.slots[index];
      let Some(source) = slot
        .source
        .clone()
        .filter(|_| slot.is_resident() && Self::is_named(slot, names))
      else {
        continue;
      };

      if !forgotten.iter().any(|known| Arc::ptr_eq(known, &source)) {
        source.forget_textures(names);
        forgotten.push(source);
      }

      self.load_again(index as u32);
    }
  }

  /// Whether a slot reads a file of one of these names: its own, or its bump where it is a terrain's heights.
  // todo: Reload a sequence's slot when its `.seq` or one of its frame files changes; only its own name is matched.
  fn is_named(slot: &TextureSlot, names: &[String]) -> bool {
    let own: String = get_texture_name(&slot.reference);
    let bump: Option<String> = (slot.role == TextureRole::TerrainHeight)
      .then(|| get_texture_name(&TextureRole::get_heights_bump(&slot.reference)));

    names.iter().any(|name| *name == own || bump.as_ref() == Some(name))
  }

  /// Loads a slot again on a loader thread where the stamp of its file no longer matches what it was read at: none for
  /// a file not found then, or read from an archive, which a file put in since has.
  pub(super) fn recheck(&mut self, slot: u32) {
    let held: &TextureSlot = &self.slots[slot as usize];

    // One still loading is read as it is now.
    if matches!(
      held.state,
      RenderTextureState::NotResident | RenderTextureState::Loading
    ) {
      return;
    }

    let recorded: Option<u64> = held.stamp;

    self.spawn_load(slot, LoadPriority::Background, move |reader| {
      reader.get_stamp() != recorded
    });
  }

  /// Has a slot's texture read, decoded and staged on a loader thread, a terrain's heights ahead of the rest.
  pub(super) fn load(&mut self, slot: u32) {
    let priority: LoadPriority = match self.slots[slot as usize].role {
      TextureRole::TerrainHeight => LoadPriority::Critical,
      _ => LoadPriority::Normal,
    };

    self.spawn_load(slot, priority, |_| true);
  }

  /// Loads a slot's texture in place of the one it shows and of any load of it still on its way.
  pub(super) fn load_again(&mut self, slot: u32) {
    self.slots[slot as usize].drop_loads();
    self.load(slot);
  }

  /// Whether a slot still loading runs behind the scene asking for it now, which then takes its load over.
  pub(super) fn is_asked_sooner(&self, slot: u32) -> bool {
    let held: &TextureSlot = &self.slots[slot as usize];

    // A lower ordinal runs sooner.
    held.state == RenderTextureState::Loading
      && held
        .loader
        .as_ref()
        .is_some_and(|loader| self.asker.get_priority() < loader.get_priority())
  }

  /// Reads a slot's texture on a loader thread where that finds it `wanted`, and the slot not freed or asked again
  /// since, and stages it unless the slot was freed or asked again during the read: what a closed scene still had
  /// queued is let go. It is launched under the asking scene's workers rather than submitted, so a scene let go never
  /// drops a load another scene waits on; the generation check skips it once nobody does.
  fn spawn_load(
    &mut self,
    slot: u32,
    priority: LoadPriority,
    wanted: impl FnOnce(&TextureReader) -> bool + Send + 'static,
  ) {
    let held: &TextureSlot = &self.slots[slot as usize];
    let TextureSlot {
      source,
      reference,
      role,
      ..
    } = held;
    let Some(source) = source else {
      return;
    };
    let reader: TextureReader = TextureReader {
      source: Arc::clone(source),
      reference: reference.clone(),
      role: *role,
      lod: held.get_own_lod().unwrap_or(self.lod),
      derived_data: self.derived_data.clone(),
    };
    let (sender, generation) = (self.sender.clone(), held.get_generation());
    let current: Arc<AtomicU32> = Arc::clone(&held.generation);
    let device: wgpu::Device = self.device.clone();
    let budget: StagingBudget = self.asker.get_staging_budget();

    self.slots[slot as usize].loader = Some(self.asker.clone());
    let _: LoadNode<()> = self.asker.launch_staged(priority, "texture", &[], move || {
      let is_current = || current.load(Ordering::Acquire) == generation;

      if !is_current() || !wanted(&reader) {
        return;
      }

      // Taken before the read, so a write landing during it is read again later rather than missed.
      let stamp: Option<u64> = reader.get_stamp();
      let read: Result<Option<LoadedTexture>, String> = reader.read();

      if !is_current() {
        return;
      }

      let texture: Result<Option<ReadyTexture>, String> = read.and_then(|loaded| {
        loaded
          .map(|loaded| ReadyTexture::stage(&device, &budget, loaded, reader.role))
          .transpose()
      });

      let _ = sender.send(TextureLoad {
        slot,
        generation,
        texture,
        stamp,
      });
    });
  }
}
