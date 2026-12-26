use xrf_renderer_contract::RenderTextureState;

use crate::scene::texture::texture_cache::TextureCache;
use crate::scene::texture::texture_cache::ready_texture::ReadyTexture;
use crate::scene::texture::texture_cache::texture_load::TextureLoad;
use crate::scene::texture::texture_cache::texture_slot::TextureSlot;

impl TextureCache {
  /// Records the copies of newly staged textures on `encoder`, and rebinds the array if a slot changed. `encoder` must
  /// be submitted before any draw that samples them.
  pub(crate) fn update(&mut self, device: &wgpu::Device, encoder: &mut wgpu::CommandEncoder) {
    self.take_loads(encoder);

    if self.is_dirty {
      self.is_dirty = false;

      for binding in &mut self.bindings {
        binding.rebind(device, &self.layout, &self.slots);
      }
    }
  }

  /// Takes the finished loads, dropping those whose slot was requested again since.
  fn take_loads(&mut self, encoder: &mut wgpu::CommandEncoder) {
    while let Ok(TextureLoad {
      slot,
      generation,
      texture,
      stamp,
    }) = self.receiver.try_recv()
    {
      let Some(held) = self
        .slots
        .get_mut(slot as usize)
        .filter(|held| held.get_generation() == generation)
      else {
        continue;
      };

      held.stamp = stamp;

      match texture {
        Ok(Some(texture)) => self.bind(encoder, slot, texture),
        Ok(None) => self.stand_in(slot, RenderTextureState::Missing),
        Err(reason) => self.stand_in(slot, RenderTextureState::Failed { reason }),
      }
    }
  }

  /// Records a ready texture's copies on `encoder` and shows it in its slot, replacing any texture or sequence there.
  /// Releases its staging bytes to the budget.
  fn bind(&mut self, encoder: &mut wgpu::CommandEncoder, slot: u32, texture: ReadyTexture) {
    let ReadyTexture {
      view,
      staged,
      sequence,
      state,
      is_blue_free,
      bytes,
      reservation,
    } = texture;
    let held: &mut TextureSlot = &mut self.slots[slot as usize];

    for texture in staged {
      texture.record(encoder);
    }

    drop(reservation);

    held.view = view;
    held.is_blue_free = is_blue_free;
    held.state = state;
    held.bytes = bytes;
    self.is_dirty = true;

    match sequence {
      Some(played) => self.sequences.insert(slot, played),
      None => self.sequences.remove(&slot),
    };
  }

  /// Shows a failed texture's placeholder: a visible checker for a base texture, else its role's neutral.
  fn stand_in(&mut self, slot: u32, state: RenderTextureState) {
    self.sequences.remove(&slot);

    let held: &mut TextureSlot = &mut self.slots[slot as usize];

    held.view = if held.role.is_diffuse() {
      self.checker.clone()
    } else {
      self.neutral[held.role as usize].clone()
    };
    held.is_blue_free = false;
    held.state = state;
    held.bytes = 0;
    self.is_dirty = true;
  }
}
