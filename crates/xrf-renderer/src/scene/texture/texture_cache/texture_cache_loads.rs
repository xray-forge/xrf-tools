use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use xrf_renderer_contract::{RenderAssetSource, RenderTextureState, get_texture_name};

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

  /// Loads again every texture of these file names (lowercase, without folder or extension), whatever its scope, and a
  /// terrain's heights where its bump is among them, their sources first forgetting where they resolved: their files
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
  pub(super) fn recheck(&self, slot: u32) {
    let held: &TextureSlot = &self.slots[slot as usize];

    // One still loading is read as it is now.
    if matches!(
      held.state,
      RenderTextureState::NotResident | RenderTextureState::Loading
    ) {
      return;
    }

    let recorded: Option<u64> = held.stamp;

    self.spawn_load(slot, move |reader| reader.get_stamp() != recorded);
  }

  /// Has a slot's texture read, decoded and staged on a loader thread, started at the next update.
  pub(super) fn load(&mut self, slot: u32) {
    self.queued.push((slot, self.slots[slot as usize].get_generation()));
  }

  /// Starts the loads asked for since the last update, a terrain's heights first and the rest by slot, skipping those
  /// whose slot was freed or asked again since.
  pub(super) fn start_loads(&mut self) {
    let mut queued: Vec<(u32, u32)> = std::mem::take(&mut self.queued);

    queued.sort_by_key(|&(slot, generation)| {
      (
        self.slots[slot as usize].role != TextureRole::TerrainHeight,
        slot,
        generation,
      )
    });
    queued.dedup();

    for (slot, generation) in queued {
      if self.slots[slot as usize].get_generation() == generation {
        self.spawn_load(slot, |_| true);
      }
    }
  }

  /// Loads a slot's texture in place of the one it shows and of any load of it still on its way.
  fn load_again(&mut self, slot: u32) {
    self.slots[slot as usize].drop_loads();
    self.load(slot);
  }

  /// Reads a slot's texture on a loader thread where that finds it `wanted`, and the slot not freed or asked again since,
  /// and stages it unless the slot was freed or asked again during the read: what a closed scene still had queued is
  /// let go.
  fn spawn_load(&self, slot: u32, wanted: impl FnOnce(&TextureReader) -> bool + Send + 'static) {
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
    };
    let (sender, generation) = (self.sender.clone(), held.get_generation());
    let current: Arc<AtomicU32> = Arc::clone(&held.generation);
    let device: wgpu::Device = self.device.clone();

    self.workers.spawn(move || {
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
          .map(|loaded| ReadyTexture::stage(&device, loaded, reader.role))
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
