use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use xrf_renderer_contract::{RenderAssetSource, RenderTextureState, get_texture_name};
use xrf_renderer_core::UploadContext;
use xrf_streaming::{LoadNode, LoadPriority, StagingBudget};

use crate::scene::texture::loaded_texture::LoadedTexture;
use crate::scene::texture::texture_cache::TextureCache;
use crate::scene::texture::texture_cache::ready_texture::ReadyTexture;
use crate::scene::texture::texture_cache::texture_load::TextureLoad;
use crate::scene::texture::texture_cache::texture_reader::TextureReader;
use crate::scene::texture::texture_cache::texture_slot::TextureSlot;
use crate::scene::texture::texture_role::TextureRole;

impl TextureCache {
  /// Changes `texture_lod` and loads every texture again, except those whose source sets its own. Each shows its old
  /// levels until the new ones arrive.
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

  /// Starts loading terrain heights, once a view first reads them for parallax occlusion or the height maps view.
  /// Without files of their own they are integrated, which is slow.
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

  /// Loads again every texture with one of these file names (lowercase, without directory or extension) in any scope,
  /// and the terrain heights derived from such a bump.
  ///
  /// Their sources first forget where the names resolved. Each texture shows its old levels until the new ones arrive.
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

  /// Returns whether a slot reads a file with one of these names, including the bump of a terrain height.
  fn is_named(slot: &TextureSlot, names: &[String]) -> bool {
    // todo: Reload a sequence's slot when its `.seq` or one of its frame files changes; only its own name is matched.
    let own: String = get_texture_name(&slot.reference);
    let bump: Option<String> = (slot.role == TextureRole::TerrainHeight)
      .then(|| get_texture_name(&TextureRole::get_heights_bump(&slot.reference)));

    names.iter().any(|name| *name == own || bump.as_ref() == Some(name))
  }

  /// Loads a slot again if its file's stamp changed since it was read. A file that was missing or came from an archive
  /// has no stamp, so a loose file added since is found too.
  pub(super) fn recheck(&mut self, slot: u32) {
    let held: &TextureSlot = &self.slots[slot as usize];

    // A slot still loading reads the current file anyway.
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

  /// Starts loading a slot's texture on a loader thread, with terrain heights ahead of the rest.
  pub(super) fn load(&mut self, slot: u32) {
    let priority: LoadPriority = match self.slots[slot as usize].role {
      TextureRole::TerrainHeight => LoadPriority::Critical,
      _ => LoadPriority::Normal,
    };

    self.spawn_load(slot, priority, |_| true);
  }

  /// Loads a slot's texture again, dropping any load still running for it.
  pub(super) fn load_again(&mut self, slot: u32) {
    self.slots[slot as usize].drop_loads();
    self.load(slot);
  }

  /// Returns whether a slot's running load belongs to a less urgent scene than the one asking now.
  pub(super) fn is_asked_sooner(&self, slot: u32) -> bool {
    let held: &TextureSlot = &self.slots[slot as usize];

    // A lower ordinal is more urgent.
    held.state == RenderTextureState::Loading
      && held
        .loader
        .as_ref()
        .is_some_and(|loader| self.asker.get_priority() < loader.get_priority())
  }

  /// Reads and stages a slot's texture on a loader thread, if `wanted` agrees there and the slot was not freed or
  /// requested again.
  ///
  /// The job is launched, not submitted, so releasing a scene never drops a load another scene waits for. The
  /// generation check, before and after the read, skips it when no scene does.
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
    let uploads: UploadContext = self.uploads.clone();
    let budget: StagingBudget = self.asker.get_staging_budget();

    self.slots[slot as usize].loader = Some(self.asker.clone());
    let _: LoadNode<()> = self.asker.launch_staged(priority, "texture", &[], move || {
      let is_current = || current.load(Ordering::Acquire) == generation;

      if !is_current() || !wanted(&reader) {
        return;
      }

      // Taken before the read, so a file written during it is read again later.
      let stamp: Option<u64> = reader.get_stamp();
      let read: Result<Option<LoadedTexture>, String> = reader.read();

      if !is_current() {
        return;
      }

      let texture: Result<Option<ReadyTexture>, String> = read.and_then(|loaded| {
        loaded
          .map(|loaded| ReadyTexture::stage(&uploads, &budget, loaded, reader.role))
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
